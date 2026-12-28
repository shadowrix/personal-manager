use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

use fs4::FileExt;
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::markdown::{
    atomic_write, parse_daily, parse_task, render_daily, render_task, status_of, DailyTaskRecord,
    ParsedDaily, ParsedTask, RecurrenceSpan, SessionRecord, StoredCheck,
};
use crate::models::{
    ChecklistItem, CreateTask, DaySummary, EditScope, RecoveryAction, RecoveryInfo, Settings,
    SettingsPatch, TaskDefinitionView, TaskStatus, TaskView, TimeEntry, TimerSnapshot, TimerStatus,
    TodayTracked, UpdateTask,
};
use crate::timeutil::{
    iso_to_ms, local_date_of, local_day_bounds_ms, local_today, ms_to_iso, parse_date, shift_date,
    weekday_name,
};

const LOCK_NAME: &str = "vault.lock";

pub struct Vault {
    root: PathBuf,
    _lock_file: File,
}

impl Vault {
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        ensure_layout(&root)?;
        recover_journal(&root)?;
        let lock_path = root.join(".tasktracker").join(LOCK_NAME);
        let lock_file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(lock_path)?;
        Ok(Self {
            root,
            _lock_file: lock_file,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn revision(&self) -> Result<u64> {
        let mut hash = 0u64;
        for path in markdown_files(&self.root)? {
            let meta = fs::metadata(&path)?;
            let modified = meta
                .modified()
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|duration| duration.as_millis() as u64)
                .unwrap_or(0);
            hash = hash.wrapping_mul(16777619).wrapping_add(modified);
            hash = hash.wrapping_add(meta.len());
        }
        Ok(hash)
    }

    pub fn list_day(&mut self, date: &str, now: i64) -> Result<Vec<TaskView>> {
        parse_date(date)?;
        self.with_write(|vault| {
            vault.split_midnight(now)?;
            let daily = vault.materialize(date)?;
            vault.views_for(&daily, now)
        })
    }

    pub fn list_definitions(&self, archived: Option<bool>) -> Result<Vec<TaskDefinitionView>> {
        self.with_read(|| {
            let mut items = Vec::new();
            for task in self.load_tasks()? {
                if archived.is_some_and(|flag| task.archived != flag) {
                    continue;
                }
                items.push(definition_view(&task)?);
            }
            items.sort_by_key(|task| task.title.to_lowercase());
            Ok(items)
        })
    }

    pub fn search(&mut self, query: &str, now: i64) -> Result<Vec<TaskView>> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return Ok(Vec::new());
        }
        let today = local_today();
        let tasks = self.list_day(&today, now)?;
        Ok(tasks
            .into_iter()
            .filter(|task| {
                task.title.to_lowercase().contains(&needle)
                    || task.description.to_lowercase().contains(&needle)
            })
            .collect())
    }

    pub fn get_task(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView> {
        self.list_day(date, now)?
            .into_iter()
            .find(|task| task.id == id)
            .ok_or_else(|| Error::TaskNotFound(id.to_string()))
    }

    pub fn create_task(&mut self, input: CreateTask, now: i64) -> Result<TaskView> {
        validate_create(&input)?;
        self.with_write(|vault| {
            let id = Uuid::new_v4().to_string();
            let created = ms_to_iso(now)?;
            let date = if input.daily {
                None
            } else {
                Some(input.date.clone().unwrap_or_else(local_today))
            };
            if let Some(date) = &date {
                parse_date(date)?;
            }
            let task = ParsedTask {
                id: id.clone(),
                title: input.title.trim().to_string(),
                icon: input.icon.trim().to_string(),
                color: input.color.trim().to_string(),
                duration_secs: (input.planned_duration_ms / 1000).max(1),
                daily: input.daily,
                date: date.clone(),
                position: 0,
                archived: false,
                created_at: created.clone(),
                recurrence: if input.daily {
                    vec![RecurrenceSpan {
                        from: local_date_of(now)?,
                        to: None,
                    }]
                } else {
                    Vec::new()
                },
                description: input.description.trim().to_string(),
                checklist: input
                    .checklist
                    .into_iter()
                    .map(|text| ChecklistItem { text, done: false })
                    .collect(),
                extra: Default::default(),
                trailing: String::new(),
            };
            let path = unique_task_path(&vault.root, &task.title, false)?;
            atomic_write(&path, &render_task(&task)?)?;
            let target_date =
                date.unwrap_or_else(|| local_date_of(now).unwrap_or_else(|_| local_today()));
            let daily = vault.materialize(&target_date)?;
            vault
                .views_for(&daily, now)?
                .into_iter()
                .find(|item| item.id == id)
                .ok_or(Error::TaskNotFound(id))
        })
    }

    pub fn update_task(
        &mut self,
        id: &str,
        date: &str,
        input: UpdateTask,
        now: i64,
    ) -> Result<TaskView> {
        self.with_write(|vault| {
            let mut task = vault.find_task(id)?;
            let scope = input.scope.unwrap_or(EditScope::Future);
            let mut daily = vault.materialize(date)?;
            let record = daily
                .tasks
                .iter_mut()
                .find(|item| item.task_id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))?;

            if let Some(title) = input.title {
                if title.trim().is_empty() {
                    return Err(Error::validation("title is required"));
                }
                record.title = title.trim().to_string();
                if scope == EditScope::Future {
                    task.title = record.title.clone();
                }
            }
            if let Some(description) = input.description {
                if scope == EditScope::Future {
                    task.description = description.trim().to_string();
                }
            }
            if let Some(icon) = input.icon {
                record.icon = icon.clone();
                if scope == EditScope::Future {
                    task.icon = icon;
                }
            }
            if let Some(color) = input.color {
                validate_color(&color)?;
                record.color = color.clone();
                if scope == EditScope::Future {
                    task.color = color;
                }
            }
            if let Some(planned) = input.planned_duration_ms {
                if planned <= 0 {
                    return Err(Error::validation(
                        "planned duration must be greater than zero",
                    ));
                }
                record.planned_duration = (planned / 1000).max(1);
                if scope == EditScope::Future {
                    task.duration_secs = record.planned_duration;
                }
            }
            if let Some(checklist) = input.checklist {
                record.checklist = checklist
                    .iter()
                    .map(|item| StoredCheck {
                        text: item.text.clone(),
                        done: item.done,
                    })
                    .collect();
                if scope == EditScope::Future {
                    task.checklist = checklist;
                }
            }
            if let Some(daily_flag) = input.daily {
                if scope == EditScope::Future {
                    apply_daily_flag(&mut task, daily_flag, date);
                }
            }
            if let Some(new_date) = input.date {
                if scope == EditScope::Future {
                    task.date = new_date;
                    task.daily = task.date.is_none() && task.daily;
                }
            }
            record.today_only = scope == EditScope::Today;
            vault.save_task(&task)?;
            vault.save_daily(&daily)?;
            let daily = vault.materialize(date)?;
            vault
                .views_for(&daily, now)?
                .into_iter()
                .find(|item| item.id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))
        })
    }

    pub fn delete_task(&mut self, id: &str) -> Result<()> {
        self.with_write(|vault| {
            let task = vault.find_task(id)?;
            fs::remove_file(&task_path(&vault.root, &task)?)?;
            Ok(())
        })
    }

    pub fn archive_task(&mut self, id: &str, archived: bool) -> Result<()> {
        self.with_write(|vault| {
            let mut task = vault.find_task(id)?;
            let current = task_path(&vault.root, &task)?;
            task.archived = archived;
            let dest_dir = if archived {
                vault.root.join("Archive")
            } else {
                vault.root.join("Tasks")
            };
            let dest = unique_path_in(&dest_dir, &task.title)?;
            atomic_write(&dest, &render_task(&task)?)?;
            if current != dest {
                fs::remove_file(current)?;
            }
            Ok(())
        })
    }

    pub fn skip_task(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView> {
        self.with_write(|vault| {
            vault.stop_if_running(id, now)?;
            let mut daily = vault.materialize(date)?;
            let record = daily
                .tasks
                .iter_mut()
                .find(|item| item.task_id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))?;
            record.status = TaskStatus::Skipped.as_str().to_string();
            vault.save_daily(&daily)?;
            vault
                .views_for(&daily, now)?
                .into_iter()
                .find(|item| item.id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))
        })
    }

    pub fn complete_task(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView> {
        self.with_write(|vault| {
            vault.close_open_session(now)?;
            let mut daily = vault.materialize(date)?;
            let record = daily
                .tasks
                .iter_mut()
                .find(|item| item.task_id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))?;
            record.status = TaskStatus::Completed.as_str().to_string();
            vault.save_daily(&daily)?;
            vault.clear_active_if(id)?;
            vault
                .views_for(&daily, now)?
                .into_iter()
                .find(|item| item.id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))
        })
    }

    pub fn reopen_task(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView> {
        self.with_write(|vault| {
            let mut daily = vault.materialize(date)?;
            let record = daily
                .tasks
                .iter_mut()
                .find(|item| item.task_id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))?;
            let tracked = tracked_ms(record, now)?;
            record.status = if tracked > 0 {
                TaskStatus::Stopped.as_str().to_string()
            } else {
                TaskStatus::Pending.as_str().to_string()
            };
            vault.save_daily(&daily)?;
            vault
                .views_for(&daily, now)?
                .into_iter()
                .find(|item| item.id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))
        })
    }

    pub fn reset_tracked_time(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView> {
        self.with_write(|vault| {
            vault.stop_if_running(id, now)?;
            let mut daily = vault.materialize(date)?;
            let record = daily
                .tasks
                .iter_mut()
                .find(|item| item.task_id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))?;
            record.sessions.clear();
            if record.status != TaskStatus::Completed.as_str()
                && record.status != TaskStatus::Skipped.as_str()
            {
                record.status = TaskStatus::Pending.as_str().to_string();
            }
            vault.save_daily(&daily)?;
            vault
                .views_for(&daily, now)?
                .into_iter()
                .find(|item| item.id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))
        })
    }

    pub fn reorder(&mut self, date: &str, ids: &[String], now: i64) -> Result<Vec<TaskView>> {
        self.with_write(|vault| {
            let mut daily = vault.materialize(date)?;
            for (index, id) in ids.iter().enumerate() {
                if let Some(record) = daily.tasks.iter_mut().find(|item| item.task_id == *id) {
                    record.position = index as i64;
                }
            }
            daily.tasks.sort_by_key(|item| item.position);
            vault.save_daily(&daily)?;
            vault.views_for(&daily, now)
        })
    }

    pub fn copy_day(&mut self, from: &str, to: &str, now: i64) -> Result<Vec<TaskView>> {
        self.with_write(|vault| {
            let source = vault.materialize(from)?;
            let mut target = vault.materialize(to)?;
            for record in source.tasks {
                if target
                    .tasks
                    .iter()
                    .any(|item| item.task_id == record.task_id)
                {
                    continue;
                }
                target.tasks.push(DailyTaskRecord {
                    sessions: Vec::new(),
                    status: TaskStatus::Pending.as_str().to_string(),
                    today_only: true,
                    ..record
                });
            }
            vault.save_daily(&target)?;
            vault.views_for(&target, now)
        })
    }

    pub fn snapshot(&mut self, now: i64) -> Result<TimerSnapshot> {
        self.with_write(|vault| {
            vault.split_midnight(now)?;
            vault.snapshot_inner(now)
        })
    }

    pub fn start_task(&mut self, id: &str, now: i64) -> Result<TimerSnapshot> {
        self.with_write(|vault| {
            vault.split_midnight(now)?;
            let date = vault.date_for_task(id, now)?;
            vault.pause_open(now)?;
            let mut daily = vault.materialize(&date)?;
            let record = daily
                .tasks
                .iter_mut()
                .find(|item| item.task_id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))?;
            if record.status == TaskStatus::Completed.as_str()
                || record.status == TaskStatus::Skipped.as_str()
            {
                return Err(Error::validation("this task cannot be started"));
            }
            record.sessions.push(SessionRecord {
                started_at: ms_to_iso(now)?,
                ended_at: None,
            });
            record.status = TaskStatus::Running.as_str().to_string();
            vault.save_daily(&daily)?;
            vault.set_active(id, &date)?;
            vault.snapshot_inner(now)
        })
    }

    pub fn pause(&mut self, now: i64) -> Result<TimerSnapshot> {
        self.with_write(|vault| {
            vault.split_midnight(now)?;
            vault.pause_open(now)?;
            vault.snapshot_inner(now)
        })
    }

    pub fn resume(&mut self, now: i64) -> Result<TimerSnapshot> {
        let active = self
            .read_state("active_task_id")?
            .ok_or(Error::NoActiveTask)?;
        self.start_task(&active, now)
    }

    pub fn stop(&mut self, now: i64) -> Result<TimerSnapshot> {
        self.with_write(|vault| {
            vault.split_midnight(now)?;
            if let Some((date, id)) = vault.open_session()? {
                vault.close_open_session(now)?;
                let mut daily = vault.load_daily(&date)?;
                if let Some(record) = daily.tasks.iter_mut().find(|item| item.task_id == id) {
                    record.status = TaskStatus::Stopped.as_str().to_string();
                }
                vault.save_daily(&daily)?;
            }
            vault.clear_active()?;
            vault.snapshot_inner(now)
        })
    }

    pub fn toggle(&mut self, now: i64) -> Result<TimerSnapshot> {
        if self.open_session_exists()? {
            self.pause(now)
        } else {
            self.resume(now)
        }
    }

    pub fn complete_active(&mut self, now: i64) -> Result<TimerSnapshot> {
        let snap = self.snapshot(now)?;
        let task = snap.active_task.ok_or(Error::NoActiveTask)?;
        let date = task.date.clone().unwrap_or_else(local_today);
        self.complete_task(&task.id, &date, now)?;
        self.snapshot(now)
    }

    pub fn next_task(&mut self, now: i64) -> Result<TimerSnapshot> {
        self.switch_neighbor(now, true)
    }

    pub fn prev_task(&mut self, now: i64) -> Result<TimerSnapshot> {
        self.switch_neighbor(now, false)
    }

    pub fn day_summary(&mut self, date: &str, now: i64) -> Result<DaySummary> {
        let tasks = self.list_day(date, now)?;
        Ok(summarize_views(date, &tasks))
    }

    pub fn today_tracked(&mut self, now: i64) -> Result<TodayTracked> {
        let date = local_today();
        let summary = self.day_summary(&date, now)?;
        Ok(TodayTracked {
            date,
            tracked_ms: summary.tracked_ms,
        })
    }

    pub fn list_time_entries(
        &mut self,
        task_id: &str,
        date: &str,
        now: i64,
    ) -> Result<Vec<TimeEntry>> {
        self.with_write(|vault| {
            vault.split_midnight(now)?;
            let daily = vault.materialize(date)?;
            let record = daily
                .tasks
                .iter()
                .find(|item| item.task_id == task_id)
                .ok_or_else(|| Error::TaskNotFound(task_id.to_string()))?;
            record
                .sessions
                .iter()
                .enumerate()
                .map(|(index, session)| {
                    Ok(TimeEntry {
                        id: format!("{task_id}:{date}:{index}"),
                        task_id: task_id.to_string(),
                        started_at: iso_to_ms(&session.started_at)?,
                        ended_at: session
                            .ended_at
                            .as_ref()
                            .map(|value| iso_to_ms(value))
                            .transpose()?,
                    })
                })
                .collect()
        })
    }

    pub fn update_time_entry(
        &mut self,
        entry_id: &str,
        started_at: i64,
        ended_at: Option<i64>,
        now: i64,
    ) -> Result<TimeEntry> {
        let parts: Vec<&str> = entry_id.split(':').collect();
        if parts.len() != 3 {
            return Err(Error::validation("invalid time entry id"));
        }
        let task_id = parts[0];
        let date = parts[1];
        let index: usize = parts[2]
            .parse()
            .map_err(|_| Error::validation("invalid time entry id"))?;
        if let Some(ended) = ended_at {
            if ended < started_at {
                return Err(Error::validation("end time cannot be before start time"));
            }
        }
        self.with_write(|vault| {
            vault.ensure_no_overlap(date, task_id, index, started_at, ended_at.unwrap_or(now))?;
            let mut daily = vault.materialize(date)?;
            let record = daily
                .tasks
                .iter_mut()
                .find(|item| item.task_id == task_id)
                .ok_or_else(|| Error::TaskNotFound(task_id.to_string()))?;
            let session = record
                .sessions
                .get_mut(index)
                .ok_or_else(|| Error::validation("time entry not found"))?;
            session.started_at = ms_to_iso(started_at)?;
            session.ended_at = ended_at.map(ms_to_iso).transpose()?;
            vault.save_daily(&daily)?;
            Ok(TimeEntry {
                id: entry_id.to_string(),
                task_id: task_id.to_string(),
                started_at,
                ended_at,
            })
        })
    }

    fn ensure_no_overlap(
        &self,
        date: &str,
        task_id: &str,
        index: usize,
        started_at: i64,
        ended_at: i64,
    ) -> Result<()> {
        let daily = self.load_daily(date)?;
        for record in &daily.tasks {
            for (session_index, session) in record.sessions.iter().enumerate() {
                if record.task_id == task_id && session_index == index {
                    continue;
                }
                let other_start = iso_to_ms(&session.started_at)?;
                let other_end = session
                    .ended_at
                    .as_ref()
                    .map(|value| iso_to_ms(value))
                    .transpose()?
                    .unwrap_or(ended_at.max(other_start));
                if crate::timeutil::overlap_ms(started_at, ended_at, other_start, other_end) > 0 {
                    return Err(Error::Overlap);
                }
            }
        }
        Ok(())
    }

    pub fn pending_recovery(&mut self, now: i64) -> Result<Option<RecoveryInfo>> {
        self.with_write(|vault| {
            vault.split_midnight(now)?;
            let Some((date, id, started)) = vault.open_session_details()? else {
                return Ok(None);
            };
            if vault.read_state("recovery_dismissed")?.as_deref() == Some(id.as_str()) {
                return Ok(None);
            }
            let elapsed = (now - started).max(0);
            if elapsed < 8 * 3_600_000 && local_date_of(started)? == local_today() {
                return Ok(None);
            }
            let daily = vault.load_daily(&date)?;
            let title = daily
                .tasks
                .iter()
                .find(|item| item.task_id == id)
                .map(|item| item.title.clone())
                .unwrap_or_else(|| id.clone());
            let planned = daily
                .tasks
                .iter()
                .find(|item| item.task_id == id)
                .map(|item| item.planned_duration * 1000)
                .unwrap_or(0);
            Ok(Some(RecoveryInfo {
                task_id: id,
                task_title: title,
                date,
                started_at: started,
                elapsed_ms: elapsed,
                planned_duration_ms: planned,
            }))
        })
    }

    pub fn apply_recovery(&mut self, action: RecoveryAction, now: i64) -> Result<TimerSnapshot> {
        self.with_write(|vault| {
            let Some((date, id, started)) = vault.open_session_details()? else {
                return Err(Error::NotRunning);
            };
            match action {
                RecoveryAction::Keep => vault.write_state("recovery_dismissed", Some(&id))?,
                RecoveryAction::Adjust { ended_at } => {
                    if ended_at < started {
                        return Err(Error::validation("end time cannot be before start time"));
                    }
                    vault.close_open_session(ended_at)?;
                    let mut daily = vault.load_daily(&date)?;
                    if let Some(record) = daily.tasks.iter_mut().find(|item| item.task_id == id) {
                        record.status = TaskStatus::Paused.as_str().to_string();
                    }
                    vault.save_daily(&daily)?;
                }
                RecoveryAction::Discard => {
                    let mut daily = vault.load_daily(&date)?;
                    if let Some(record) = daily.tasks.iter_mut().find(|item| item.task_id == id) {
                        record.sessions.retain(|session| session.ended_at.is_some());
                        record.status = TaskStatus::Paused.as_str().to_string();
                    }
                    vault.save_daily(&daily)?;
                }
            }
            vault.snapshot_inner(now)
        })
    }

    pub fn take_overtime_notification(&mut self, now: i64) -> Result<Option<String>> {
        self.with_write(|vault| {
            let snap = vault.snapshot_inner(now)?;
            let Some(task) = snap.active_task else {
                return Ok(None);
            };
            if snap.status != TimerStatus::Running || snap.elapsed_ms < snap.planned_ms {
                return Ok(None);
            }
            let key = format!("{}:{}", task.id, task.date.clone().unwrap_or_default());
            if vault.read_state("overtime_notified")?.as_deref() == Some(key.as_str()) {
                return Ok(None);
            }
            vault.write_state("overtime_notified", Some(&key))?;
            Ok(Some(task.title))
        })
    }

    pub fn get_settings(&self) -> Result<Settings> {
        self.with_read(|| self.load_settings())
    }

    pub fn update_settings(&mut self, patch: SettingsPatch) -> Result<Settings> {
        self.with_write(|vault| {
            let mut settings = vault.load_settings()?;
            if let Some(theme) = patch.theme {
                settings.theme = theme;
            }
            if let Some(accent) = patch.accent_color {
                validate_color(&accent)?;
                settings.accent_color = accent;
            }
            if let Some(day) = patch.first_day_of_week {
                settings.first_day_of_week = day;
            }
            if let Some(format) = patch.time_format {
                settings.time_format = format;
            }
            if let Some(enabled) = patch.notifications_enabled {
                settings.notifications_enabled = enabled;
            }
            if let Some(duration) = patch.default_task_duration_ms {
                settings.default_task_duration_ms = duration;
            }
            if let Some(format) = patch.timer_display_format {
                settings.timer_display_format = format;
            }
            if let Some(length) = patch.waybar_title_length {
                settings.waybar_title_length = length;
            }
            if let Some(show) = patch.waybar_show_icon {
                settings.waybar_show_icon = show;
            }
            if let Some(nerd) = patch.waybar_nerd_font {
                settings.waybar_nerd_font = nerd;
            }
            if let Some(icons) = patch.recent_icons {
                settings.recent_icons = icons;
            }
            if let Some(path) = patch.vault_path {
                crate::paths::write_configured_vault(&path)?;
                settings.vault_path = path;
            }
            vault.save_settings(&settings)?;
            Ok(settings)
        })
    }

    pub fn daily_notes(&mut self, date: &str) -> Result<String> {
        self.with_write(|vault| Ok(vault.materialize(date)?.notes))
    }

    pub fn set_daily_notes(&mut self, date: &str, notes: &str) -> Result<()> {
        self.with_write(|vault| {
            let mut daily = vault.materialize(date)?;
            daily.notes = notes.to_string();
            vault.save_daily(&daily)
        })
    }

    pub fn calendar_month(
        &mut self,
        year: i32,
        month: u32,
        now: i64,
    ) -> Result<Vec<crate::models::CalendarDay>> {
        let (from, to) = crate::timeutil::month_bounds(year, month)?;
        let mut days = Vec::new();
        let mut cursor = from;
        loop {
            let materialized = daily_path(&self.root, &cursor).exists();
            let daily = self.inspect_day(&cursor, now)?;
            let views = self.views_for(&daily, now)?;
            let summary = summarize_views(&cursor, &views);
            days.push(crate::models::CalendarDay {
                date: cursor.clone(),
                planned_ms: summary.planned_ms,
                tracked_ms: summary.tracked_ms,
                completed: summary.completed_count,
                total: summary.total_count,
                materialized,
            });
            if cursor == to {
                break;
            }
            cursor = crate::timeutil::shift_date(&cursor, 1)?;
        }
        Ok(days)
    }

    fn switch_neighbor(&mut self, now: i64, next: bool) -> Result<TimerSnapshot> {
        let snap = self.snapshot(now)?;
        let date = snap
            .active_task
            .as_ref()
            .and_then(|task| task.date.clone())
            .unwrap_or_else(local_today);
        let tasks = self.list_day(&date, now)?;
        let actionable: Vec<_> = tasks
            .iter()
            .filter(|task| task.status.is_actionable())
            .collect();
        if actionable.is_empty() {
            return Ok(snap);
        }
        let current = snap.active_task.as_ref().map(|task| task.id.clone());
        let target = match (current.as_deref(), next) {
            (None, true) => actionable.first().map(|task| task.id.clone()),
            (None, false) => actionable.last().map(|task| task.id.clone()),
            (Some(id), true) => actionable
                .iter()
                .position(|task| task.id == id)
                .and_then(|index| actionable.get(index + 1))
                .map(|task| task.id.clone()),
            (Some(id), false) => actionable
                .iter()
                .position(|task| task.id == id)
                .and_then(|index| index.checked_sub(1).and_then(|prev| actionable.get(prev)))
                .map(|task| task.id.clone()),
        };
        let Some(target) = target else {
            return Ok(snap);
        };
        if current.as_deref() == Some(target.as_str()) && snap.status == TimerStatus::Running {
            return Ok(snap);
        }
        self.start_task(&target, now)
    }

    fn snapshot_inner(&mut self, now: i64) -> Result<TimerSnapshot> {
        let open = self.open_session_details()?;
        let active_id = if let Some((_, id, _)) = &open {
            Some(id.clone())
        } else {
            self.read_state("active_task_id")?
        };
        let date = if let Some((date, _, _)) = &open {
            date.clone()
        } else {
            self.read_state("active_date")?.unwrap_or_else(local_today)
        };
        let active_task = if let Some(id) = active_id {
            let daily = self.materialize(&date)?;
            self.views_for(&daily, now)?
                .into_iter()
                .find(|task| task.id == id)
        } else {
            None
        };
        let status = if open.is_some() {
            TimerStatus::Running
        } else if active_task
            .as_ref()
            .is_some_and(|task| task.status == TaskStatus::Paused)
        {
            TimerStatus::Paused
        } else {
            TimerStatus::Idle
        };
        let (elapsed, planned) = active_task
            .as_ref()
            .map(|task| (task.tracked_duration_ms, task.planned_duration_ms))
            .unwrap_or((0, 0));
        Ok(TimerSnapshot {
            status,
            active_task,
            elapsed_ms: elapsed,
            planned_ms: planned,
            remaining_ms: (planned - elapsed).max(0),
            overtime_ms: (elapsed - planned).max(0),
            progress: if planned <= 0 {
                0.0
            } else {
                elapsed as f64 / planned as f64
            },
            now_ms: now,
            open_started_at: open.map(|(_, _, started)| started),
        })
    }

    fn materialize(&mut self, date: &str) -> Result<ParsedDaily> {
        parse_date(date)?;
        let path = daily_path(&self.root, date);
        let mut daily = if path.exists() {
            parse_daily(&fs::read_to_string(&path)?, &path.display().to_string())?
        } else {
            ParsedDaily {
                date: date.to_string(),
                tasks: Vec::new(),
                notes: String::new(),
                extra: Default::default(),
                heading: weekday_name(date).unwrap_or_else(|_| date.to_string()),
            }
        };
        let mut changed = !path.exists();
        changed |= self.append_missing_tasks(&mut daily, date)?;
        if changed {
            self.save_daily(&daily)?;
        }
        Ok(daily)
    }

    fn append_missing_tasks(&self, daily: &mut ParsedDaily, date: &str) -> Result<bool> {
        let mut changed = false;
        let mut next_position = daily
            .tasks
            .iter()
            .map(|item| item.position)
            .max()
            .unwrap_or(-1)
            + 1;
        for task in self.load_tasks()? {
            if task.archived {
                continue;
            }
            if daily.tasks.iter().any(|item| item.task_id == task.id) {
                continue;
            }
            if !task_applies(&task, date)? {
                continue;
            }
            daily.tasks.push(DailyTaskRecord {
                task_id: task.id.clone(),
                title: task.title.clone(),
                icon: task.icon.clone(),
                color: task.color.clone(),
                planned_duration: task.duration_secs,
                status: TaskStatus::Pending.as_str().to_string(),
                position: next_position,
                sessions: Vec::new(),
                checklist: task
                    .checklist
                    .iter()
                    .map(|item| StoredCheck {
                        text: item.text.clone(),
                        done: false,
                    })
                    .collect(),
                today_only: false,
            });
            next_position += 1;
            changed = true;
        }
        daily.tasks.sort_by_key(|item| item.position);
        Ok(changed)
    }

    fn views_for(&self, daily: &ParsedDaily, now: i64) -> Result<Vec<TaskView>> {
        let definitions: HashMap<_, _> = self
            .load_tasks()?
            .into_iter()
            .map(|task| (task.id.clone(), task))
            .collect();
        let mut views = Vec::new();
        for record in &daily.tasks {
            let definition = definitions.get(&record.task_id);
            let tracked = tracked_ms(record, now)?;
            let planned = record.planned_duration * 1000;
            views.push(TaskView {
                id: record.task_id.clone(),
                title: record.title.clone(),
                description: definition
                    .map(|task| task.description.clone())
                    .unwrap_or_default(),
                icon: record.icon.clone(),
                color: record.color.clone(),
                planned_duration_ms: planned,
                daily: definition.map(|task| task.daily).unwrap_or(false),
                date: Some(daily.date.clone()),
                position: record.position,
                status: status_of(record),
                archived: definition.map(|task| task.archived).unwrap_or(false),
                created_at: definition
                    .and_then(|task| iso_to_ms(&task.created_at).ok())
                    .unwrap_or(0),
                checklist: if record.checklist.is_empty() {
                    definition
                        .map(|task| task.checklist.clone())
                        .unwrap_or_default()
                } else {
                    record
                        .checklist
                        .iter()
                        .map(|item| ChecklistItem {
                            text: item.text.clone(),
                            done: item.done,
                        })
                        .collect()
                },
                tracked_duration_ms: tracked,
                remaining_ms: (planned - tracked).max(0),
                overtime_ms: (tracked - planned).max(0),
                progress: if planned <= 0 {
                    0.0
                } else {
                    tracked as f64 / planned as f64
                },
                today_only: record.today_only,
                path: definition
                    .and_then(|task| task_path(&self.root, task).ok())
                    .map(|path| path.display().to_string())
                    .unwrap_or_default(),
            });
        }
        Ok(views)
    }

    pub(crate) fn split_midnight(&mut self, now: i64) -> Result<()> {
        loop {
            if !self.split_midnight_once(now)? {
                break;
            }
        }
        Ok(())
    }

    fn split_midnight_once(&mut self, now: i64) -> Result<bool> {
        let Some((date, id, started)) = self.open_session_details()? else {
            return Ok(false);
        };
        let today = local_date_of(now)?;
        if date == today && local_date_of(started)? == today {
            return Ok(false);
        }
        let (_, midnight) = local_day_bounds_ms(&date)?;
        if now < midnight {
            return Ok(false);
        }
        let next = shift_date(&date, 1)?;
        self.write_journal(&[daily_path(&self.root, &date), daily_path(&self.root, &next)])?;
        let mut daily = self.load_daily(&date)?;
        if let Some(record) = daily.tasks.iter_mut().find(|item| item.task_id == id) {
            if let Some(session) = record
                .sessions
                .iter_mut()
                .rev()
                .find(|item| item.ended_at.is_none())
            {
                session.ended_at = Some(ms_to_iso(midnight)?);
                record.status = TaskStatus::Paused.as_str().to_string();
            }
        }
        self.save_daily(&daily)?;
        let mut next_daily = self.materialize(&next)?;
        if let Some(record) = next_daily.tasks.iter_mut().find(|item| item.task_id == id) {
            record.sessions.push(SessionRecord {
                started_at: ms_to_iso(midnight)?,
                ended_at: None,
            });
            record.status = TaskStatus::Running.as_str().to_string();
        } else if let Ok(task) = self.find_task(&id) {
            next_daily.tasks.push(DailyTaskRecord {
                task_id: task.id,
                title: task.title,
                icon: task.icon,
                color: task.color,
                planned_duration: task.duration_secs,
                status: TaskStatus::Running.as_str().to_string(),
                position: next_daily.tasks.len() as i64,
                sessions: vec![SessionRecord {
                    started_at: ms_to_iso(midnight)?,
                    ended_at: None,
                }],
                checklist: Vec::new(),
                today_only: false,
            });
        }
        self.save_daily(&next_daily)?;
        self.set_active(&id, &next)?;
        self.clear_journal()?;
        let _ = today;
        Ok(true)
    }

    fn pause_open(&mut self, now: i64) -> Result<()> {
        let Some((date, id)) = self.open_session()? else {
            return Ok(());
        };
        self.close_open_session(now)?;
        let mut daily = self.load_daily(&date)?;
        if let Some(record) = daily.tasks.iter_mut().find(|item| item.task_id == id) {
            record.status = TaskStatus::Paused.as_str().to_string();
        }
        self.save_daily(&daily)?;
        self.set_active(&id, &date)?;
        Ok(())
    }

    fn close_open_session(&mut self, now: i64) -> Result<()> {
        for path in daily_files(&self.root)? {
            let mut daily = parse_daily(&fs::read_to_string(&path)?, &path.display().to_string())?;
            let mut changed = false;
            for record in &mut daily.tasks {
                for session in &mut record.sessions {
                    if session.ended_at.is_none() {
                        let started = iso_to_ms(&session.started_at)?;
                        session.ended_at = Some(ms_to_iso(now.max(started))?);
                        changed = true;
                    }
                }
            }
            if changed {
                self.save_daily(&daily)?;
            }
        }
        Ok(())
    }

    fn stop_if_running(&mut self, id: &str, now: i64) -> Result<()> {
        if let Some((_, open_id)) = self.open_session()? {
            if open_id == id {
                self.close_open_session(now)?;
            }
        }
        Ok(())
    }

    fn open_session(&self) -> Result<Option<(String, String)>> {
        Ok(self.open_session_details()?.map(|(date, id, _)| (date, id)))
    }

    fn open_session_exists(&self) -> Result<bool> {
        Ok(self.open_session()?.is_some())
    }

    fn open_session_details(&self) -> Result<Option<(String, String, i64)>> {
        for path in daily_files(&self.root)? {
            let daily = parse_daily(&fs::read_to_string(&path)?, &path.display().to_string())?;
            for record in daily.tasks {
                for session in record.sessions {
                    if session.ended_at.is_none() {
                        return Ok(Some((
                            daily.date,
                            record.task_id,
                            iso_to_ms(&session.started_at)?,
                        )));
                    }
                }
            }
        }
        Ok(None)
    }

    fn date_for_task(&mut self, id: &str, now: i64) -> Result<String> {
        let task = self.find_task(id)?;
        if let Some(date) = task.date.clone() {
            self.materialize(&date)?;
            return Ok(date);
        }
        let today = local_date_of(now).unwrap_or_else(|_| local_today());
        self.materialize(&today)?;
        Ok(today)
    }

    pub(crate) fn inspect_day(&self, date: &str, now: i64) -> Result<ParsedDaily> {
        parse_date(date)?;
        let path = daily_path(&self.root, date);
        let mut daily = if path.exists() {
            parse_daily(&fs::read_to_string(&path)?, &path.display().to_string())?
        } else {
            ParsedDaily {
                date: date.to_string(),
                tasks: Vec::new(),
                notes: String::new(),
                extra: Default::default(),
                heading: weekday_name(date).unwrap_or_else(|_| date.to_string()),
            }
        };
        self.append_missing_tasks(&mut daily, date)?;
        let _ = now;
        Ok(daily)
    }

    pub(crate) fn load_tasks(&self) -> Result<Vec<ParsedTask>> {
        let mut tasks = Vec::new();
        for dir in [self.root.join("Tasks"), self.root.join("Archive")] {
            if !dir.exists() {
                continue;
            }
            for entry in fs::read_dir(dir)? {
                let path = entry?.path();
                if path.extension().and_then(|ext| ext.to_str()) != Some("md") {
                    continue;
                }
                let content = fs::read_to_string(&path)?;
                match parse_task(&content, &path.display().to_string()) {
                    Ok(task) => tasks.push(task),
                    Err(err) => {
                        // Keep going so one bad file does not hide the rest of the vault.
                        eprintln!("{err}");
                    }
                }
            }
        }
        Ok(tasks)
    }

    fn find_task(&self, id: &str) -> Result<ParsedTask> {
        self.load_tasks()?
            .into_iter()
            .find(|task| task.id == id)
            .ok_or_else(|| Error::TaskNotFound(id.to_string()))
    }

    fn save_task(&self, task: &ParsedTask) -> Result<()> {
        let path = task_path(&self.root, task)?;
        // Never overwrite a file we could not parse.
        if path.exists() {
            let current = fs::read_to_string(&path)?;
            parse_task(&current, &path.display().to_string())?;
        }
        atomic_write(&path, &render_task(task)?)
    }

    fn load_daily(&self, date: &str) -> Result<ParsedDaily> {
        let path = daily_path(&self.root, date);
        if !path.exists() {
            return Ok(ParsedDaily {
                date: date.to_string(),
                tasks: Vec::new(),
                notes: String::new(),
                extra: Default::default(),
                heading: weekday_name(date).unwrap_or_else(|_| date.to_string()),
            });
        }
        parse_daily(&fs::read_to_string(&path)?, &path.display().to_string())
    }

    fn save_daily(&self, daily: &ParsedDaily) -> Result<()> {
        let path = daily_path(&self.root, &daily.date);
        if path.exists() {
            let current = fs::read_to_string(&path)?;
            parse_daily(&current, &path.display().to_string())?;
        }
        atomic_write(&path, &render_daily(daily)?)
    }

    pub(crate) fn load_settings(&self) -> Result<Settings> {
        let path = self.root.join("Settings").join("Settings.md");
        let mut settings = Settings {
            vault_path: self.root.display().to_string(),
            ..Settings::default()
        };
        if !path.exists() {
            return Ok(settings);
        }
        let content = fs::read_to_string(&path)?;
        let (yaml, _) = crate::markdown::split_document(&content)?;
        if yaml.trim().is_empty() {
            return Ok(settings);
        }
        let parsed: SettingsFile = serde_yaml_ng::from_str(&yaml)?;
        settings.theme = parsed.theme.unwrap_or(settings.theme);
        settings.accent_color = parsed.accent_color.unwrap_or(settings.accent_color);
        settings.first_day_of_week = parsed
            .first_day_of_week
            .unwrap_or(settings.first_day_of_week);
        settings.time_format = parsed.time_format.unwrap_or(settings.time_format);
        settings.notifications_enabled = parsed
            .notifications_enabled
            .unwrap_or(settings.notifications_enabled);
        settings.default_task_duration_ms = parsed
            .default_task_duration_ms
            .unwrap_or(settings.default_task_duration_ms);
        settings.timer_display_format = parsed
            .timer_display_format
            .unwrap_or(settings.timer_display_format);
        settings.waybar_title_length = parsed
            .waybar_title_length
            .unwrap_or(settings.waybar_title_length);
        settings.waybar_show_icon = parsed.waybar_show_icon.unwrap_or(settings.waybar_show_icon);
        settings.waybar_nerd_font = parsed.waybar_nerd_font.unwrap_or(settings.waybar_nerd_font);
        settings.recent_icons = parsed.recent_icons.unwrap_or_default();
        Ok(settings)
    }

    fn save_settings(&self, settings: &Settings) -> Result<()> {
        let path = self.root.join("Settings").join("Settings.md");
        let file = SettingsFile {
            theme: Some(settings.theme.clone()),
            accent_color: Some(settings.accent_color.clone()),
            first_day_of_week: Some(settings.first_day_of_week),
            time_format: Some(settings.time_format.clone()),
            notifications_enabled: Some(settings.notifications_enabled),
            default_task_duration_ms: Some(settings.default_task_duration_ms),
            timer_display_format: Some(settings.timer_display_format.clone()),
            waybar_title_length: Some(settings.waybar_title_length),
            waybar_show_icon: Some(settings.waybar_show_icon),
            waybar_nerd_font: Some(settings.waybar_nerd_font),
            recent_icons: Some(settings.recent_icons.clone()),
        };
        let yaml = serde_yaml_ng::to_string(&file)?;
        atomic_write(&path, &format!("---\n{yaml}---\n\n# Settings\n"))
    }

    fn read_state(&self, key: &str) -> Result<Option<String>> {
        let path = self.root.join(".tasktracker").join("state.json");
        if !path.exists() {
            return Ok(None);
        }
        let value: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
        Ok(value
            .get(key)
            .and_then(|item| item.as_str())
            .map(ToOwned::to_owned))
    }

    fn write_state(&self, key: &str, value: Option<&str>) -> Result<()> {
        let path = self.root.join(".tasktracker").join("state.json");
        let mut map = if path.exists() {
            serde_json::from_str(&fs::read_to_string(&path)?)?
        } else {
            serde_json::Map::new()
        };
        match value {
            Some(value) => {
                map.insert(
                    key.to_string(),
                    serde_json::Value::String(value.to_string()),
                );
            }
            None => {
                map.remove(key);
            }
        }
        atomic_write(&path, &serde_json::to_string_pretty(&map)?)
    }

    fn set_active(&self, id: &str, date: &str) -> Result<()> {
        self.write_state("active_task_id", Some(id))?;
        self.write_state("active_date", Some(date))
    }

    fn clear_active(&self) -> Result<()> {
        self.write_state("active_task_id", None)?;
        self.write_state("active_date", None)
    }

    fn clear_active_if(&self, id: &str) -> Result<()> {
        if self.read_state("active_task_id")?.as_deref() == Some(id) {
            self.clear_active()?;
        }
        Ok(())
    }

    fn write_journal(&self, paths: &[PathBuf]) -> Result<()> {
        let journal = self.root.join(".tasktracker").join("journal");
        fs::create_dir_all(&journal)?;
        for path in paths {
            if !path.exists() {
                continue;
            }
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("file.md");
            fs::copy(path, journal.join(format!("{name}.bak")))?;
        }
        Ok(())
    }

    fn clear_journal(&self) -> Result<()> {
        let journal = self.root.join(".tasktracker").join("journal");
        if journal.exists() {
            fs::remove_dir_all(journal)?;
        }
        Ok(())
    }

    pub fn invalid_files(&self) -> Result<Vec<String>> {
        let mut errors = Vec::new();
        for path in markdown_files(&self.root)? {
            let content = fs::read_to_string(&path)?;
            let display = path.display().to_string();
            let result = if path
                .parent()
                .and_then(|parent| parent.file_name())
                .and_then(|name| name.to_str())
                == Some("Settings")
            {
                crate::markdown::split_document(&content).map(|_| ())
            } else if display.contains("/Daily/") {
                parse_daily(&content, &display).map(|_| ())
            } else {
                parse_task(&content, &display).map(|_| ())
            };
            if let Err(err) = result {
                errors.push(err.to_string());
            }
        }
        Ok(errors)
    }

    pub fn duplicate_task(&mut self, id: &str, now: i64) -> Result<TaskView> {
        let source = self.find_task(id)?;
        self.create_task(
            CreateTask {
                title: format!("{} copy", source.title),
                description: source.description,
                icon: source.icon,
                color: source.color,
                planned_duration_ms: source.duration_secs * 1000,
                daily: source.daily,
                date: source.date,
                checklist: source.checklist.into_iter().map(|item| item.text).collect(),
            },
            now,
        )
    }

    pub fn move_task(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView> {
        parse_date(date)?;
        self.with_write(|vault| {
            let mut task = vault.find_task(id)?;
            if task.daily {
                return Err(Error::validation(
                    "daily tasks stay on every day; disable recurrence to move a one-time task",
                ));
            }
            task.date = Some(date.to_string());
            vault.save_task(&task)?;
            let daily = vault.materialize(date)?;
            vault
                .views_for(&daily, now)?
                .into_iter()
                .find(|item| item.id == id)
                .ok_or_else(|| Error::TaskNotFound(id.to_string()))
        })
    }

    pub fn copy_task(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView> {
        parse_date(date)?;
        let source = self.find_task(id)?;
        self.create_task(
            CreateTask {
                title: source.title,
                description: source.description,
                icon: source.icon,
                color: source.color,
                planned_duration_ms: source.duration_secs * 1000,
                daily: false,
                date: Some(date.to_string()),
                checklist: source.checklist.into_iter().map(|item| item.text).collect(),
            },
            now,
        )
    }

    pub(crate) fn with_write<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        FileExt::lock(&self._lock_file)?;
        let result = f(self);
        let _ = FileExt::unlock(&self._lock_file);
        result
    }

    pub(crate) fn with_read<T>(&self, f: impl FnOnce() -> Result<T>) -> Result<T> {
        FileExt::lock_shared(&self._lock_file)?;
        let result = f();
        let _ = FileExt::unlock(&self._lock_file);
        result
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct SettingsFile {
    theme: Option<String>,
    accent_color: Option<String>,
    first_day_of_week: Option<i64>,
    time_format: Option<String>,
    notifications_enabled: Option<bool>,
    default_task_duration_ms: Option<i64>,
    timer_display_format: Option<String>,
    waybar_title_length: Option<i64>,
    waybar_show_icon: Option<bool>,
    waybar_nerd_font: Option<bool>,
    recent_icons: Option<Vec<String>>,
}

fn ensure_layout(root: &Path) -> Result<()> {
    for dir in ["Tasks", "Daily", "Settings", "Archive", ".tasktracker"] {
        fs::create_dir_all(root.join(dir))?;
    }
    Ok(())
}

fn recover_journal(root: &Path) -> Result<()> {
    let journal = root.join(".tasktracker").join("journal");
    if !journal.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(&journal)? {
        let path = entry?.path();
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        let Some(original) = name.strip_suffix(".bak") else {
            continue;
        };
        let dest = find_named_markdown(root, original)?;
        if path.exists() {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&path, dest)?;
        }
    }
    fs::remove_dir_all(journal)?;
    Ok(())
}

fn find_named_markdown(root: &Path, name: &str) -> Result<PathBuf> {
    for path in markdown_files(root)? {
        if path.file_name().and_then(|value| value.to_str()) == Some(name) {
            return Ok(path);
        }
    }
    if name.starts_with("20") {
        return Ok(daily_path(root, name.trim_end_matches(".md")));
    }
    Ok(root.join("Tasks").join(name))
}

fn daily_path(root: &Path, date: &str) -> PathBuf {
    let year = &date[0..4];
    let month = &date[5..7];
    root.join("Daily")
        .join(year)
        .join(month)
        .join(format!("{date}.md"))
}

fn daily_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let daily = root.join("Daily");
    if !daily.exists() {
        return Ok(files);
    }
    for year in fs::read_dir(daily)? {
        let year = year?.path();
        if !year.is_dir() {
            continue;
        }
        for month in fs::read_dir(year)? {
            let month = month?.path();
            if !month.is_dir() {
                continue;
            }
            for file in fs::read_dir(month)? {
                let path = file?.path();
                if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
                    files.push(path);
                }
            }
        }
    }
    Ok(files)
}

fn markdown_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = daily_files(root)?;
    for dir in ["Tasks", "Archive", "Settings"] {
        let path = root.join(dir);
        if !path.exists() {
            continue;
        }
        for entry in fs::read_dir(path)? {
            let path = entry?.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
                files.push(path);
            }
        }
    }
    Ok(files)
}

fn unique_task_path(root: &Path, title: &str, archived: bool) -> Result<PathBuf> {
    let dir = if archived {
        root.join("Archive")
    } else {
        root.join("Tasks")
    };
    unique_path_in(&dir, title)
}

fn unique_path_in(dir: &Path, title: &str) -> Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let base = sanitize_filename(title);
    let mut candidate = dir.join(format!("{base}.md"));
    let mut n = 2;
    while candidate.exists() {
        candidate = dir.join(format!("{base} ({n}).md"));
        n += 1;
    }
    Ok(candidate)
}

fn sanitize_filename(title: &str) -> String {
    let mut name: String = title
        .chars()
        .map(|ch| match ch {
            '/' | '\\' | '\0' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => ' ',
            other => other,
        })
        .collect();
    name = name.trim().trim_start_matches('.').to_string();
    if name.is_empty() {
        "Untitled".to_string()
    } else {
        name
    }
}

fn task_path(root: &Path, task: &ParsedTask) -> Result<PathBuf> {
    for dir in [root.join("Tasks"), root.join("Archive")] {
        if !dir.exists() {
            continue;
        }
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("md") {
                continue;
            }
            let content = fs::read_to_string(&path)?;
            if let Ok(parsed) = parse_task(&content, &path.display().to_string()) {
                if parsed.id == task.id {
                    return Ok(path);
                }
            }
        }
    }
    unique_task_path(root, &task.title, task.archived)
}

fn task_applies(task: &ParsedTask, date: &str) -> Result<bool> {
    if task.daily {
        if task.recurrence.is_empty() {
            return Ok(true);
        }
        for span in &task.recurrence {
            let after_from = date >= span.from.as_str();
            let before_to = span.to.as_ref().is_none_or(|to| date <= to.as_str());
            if after_from && before_to {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    Ok(task.date.as_deref() == Some(date))
}

fn apply_daily_flag(task: &mut ParsedTask, daily: bool, date: &str) {
    if daily == task.daily {
        return;
    }
    task.daily = daily;
    if daily {
        task.date = None;
        task.recurrence.push(RecurrenceSpan {
            from: date.to_string(),
            to: None,
        });
    } else {
        if let Some(span) = task.recurrence.last_mut() {
            span.to = Some(date.to_string());
        }
        task.date = Some(date.to_string());
    }
}

fn summarize_views(date: &str, tasks: &[TaskView]) -> DaySummary {
    let mut planned = 0;
    let mut remaining = 0;
    let mut completed = 0;
    let mut skipped = 0;
    let mut tracked = 0;
    for task in tasks {
        if task.status == TaskStatus::Skipped {
            skipped += 1;
            continue;
        }
        planned += task.planned_duration_ms;
        remaining += task.remaining_ms;
        tracked += task.tracked_duration_ms;
        if task.status == TaskStatus::Completed {
            completed += 1;
        }
    }
    let progress = if planned <= 0 {
        0.0
    } else {
        (tracked as f64 / planned as f64).min(1.0)
    };
    DaySummary {
        date: date.to_string(),
        planned_ms: planned,
        tracked_ms: tracked,
        remaining_planned_ms: remaining,
        completed_count: completed,
        skipped_count: skipped,
        total_count: tasks.len() as i64,
        progress,
    }
}

fn tracked_ms(record: &DailyTaskRecord, now: i64) -> Result<i64> {
    let mut total = 0;
    for session in &record.sessions {
        let start = iso_to_ms(&session.started_at)?;
        let end = match &session.ended_at {
            Some(value) => iso_to_ms(value)?,
            None => now,
        };
        total += (end - start).max(0);
    }
    Ok(total)
}

fn definition_view(task: &ParsedTask) -> Result<TaskDefinitionView> {
    Ok(TaskDefinitionView {
        id: task.id.clone(),
        title: task.title.clone(),
        description: task.description.clone(),
        icon: task.icon.clone(),
        color: task.color.clone(),
        planned_duration_ms: task.duration_secs * 1000,
        daily: task.daily,
        date: task.date.clone(),
        archived: task.archived,
        created_at: iso_to_ms(&task.created_at).unwrap_or(0),
        checklist: task.checklist.clone(),
        path: String::new(),
    })
}

fn validate_create(input: &CreateTask) -> Result<()> {
    if input.title.trim().is_empty() {
        return Err(Error::validation("title is required"));
    }
    if input.planned_duration_ms <= 0 {
        return Err(Error::validation(
            "planned duration must be greater than zero",
        ));
    }
    validate_color(&input.color)?;
    if !input.daily {
        if let Some(date) = &input.date {
            parse_date(date)?;
        }
    }
    Ok(())
}

fn validate_color(color: &str) -> Result<()> {
    let valid = color.len() == 7
        && color.starts_with('#')
        && color.chars().skip(1).all(|ch| ch.is_ascii_hexdigit());
    if valid {
        Ok(())
    } else {
        Err(Error::validation("color must be a hex value like #8B9CF7"))
    }
}
