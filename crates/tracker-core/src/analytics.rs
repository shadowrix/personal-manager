use std::collections::HashMap;

use chrono::Datelike;

use crate::error::Result;
use crate::markdown::{status_of, DailyTaskRecord};
use crate::models::{
    AnalyticsDay, AnalyticsRange, AnalyticsReport, AnalyticsSummary, AnalyticsTask,
    AnalyticsTaskSlice, HeatmapCell, TaskStatus, TimelineSegment,
};
use crate::timeutil::{iso_to_ms, local_today, parse_date, shift_date};
use crate::vault::Vault;

impl Vault {
    pub fn analytics(
        &mut self,
        range: AnalyticsRange,
        from: Option<&str>,
        to: Option<&str>,
        task_id: Option<&str>,
        now: i64,
    ) -> Result<AnalyticsReport> {
        self.with_write(|vault| {
            vault.split_midnight(now)?;
            vault.analytics_inner(range, from, to, task_id, now)
        })
    }

    fn analytics_inner(
        &self,
        range: AnalyticsRange,
        from: Option<&str>,
        to: Option<&str>,
        task_filter: Option<&str>,
        now: i64,
    ) -> Result<AnalyticsReport> {
        let settings = self.load_settings()?;
        let (from, to) = resolve_range(range, from, to, settings.first_day_of_week)?;
        let days_span = day_count(&from, &to)?;
        let previous_to = shift_date(&from, -1)?;
        let previous_from = shift_date(&previous_to, 1 - days_span)?;

        let days = collect_days(self, &from, &to, task_filter, now)?;
        let previous_days = collect_days(self, &previous_from, &previous_to, task_filter, now)?;
        let summary = summarize(&days, days_span);
        let previous_summary = summarize(&previous_days, days_span);
        let tasks = summarize_tasks(self, &from, &to, task_filter, now)?;
        let timeline = collect_timeline(self, &from, &to, task_filter, now)?;
        let heatmap = days
            .iter()
            .map(|day| HeatmapCell {
                date: day.date.clone(),
                tracked_ms: day.tracked_ms,
                level: heat_level(day.tracked_ms),
            })
            .collect();

        let mut longest_session_ms = 0;
        let mut first_session_start = None;
        let mut last_session_end = None;
        for segment in &timeline {
            longest_session_ms = longest_session_ms.max(segment.ended_at - segment.started_at);
            first_session_start = Some(
                first_session_start
                    .map(|value: i64| value.min(segment.started_at))
                    .unwrap_or(segment.started_at),
            );
            last_session_end = Some(
                last_session_end
                    .map(|value: i64| value.max(segment.ended_at))
                    .unwrap_or(segment.ended_at),
            );
        }

        let most_active_day = days
            .iter()
            .max_by_key(|day| day.tracked_ms)
            .filter(|day| day.tracked_ms > 0)
            .map(|day| day.date.clone());
        let least_active_day = days
            .iter()
            .filter(|day| day.scheduled > 0)
            .min_by_key(|day| day.tracked_ms)
            .map(|day| day.date.clone());

        let (current_streak, longest_streak) = streaks(&days);

        Ok(AnalyticsReport {
            range: format!("{range:?}").to_lowercase(),
            from,
            to,
            previous_from,
            previous_to,
            summary,
            previous_summary,
            days,
            tasks,
            timeline,
            heatmap,
            longest_session_ms,
            first_session_start,
            last_session_end,
            most_active_day,
            least_active_day,
            current_streak,
            longest_streak,
        })
    }
}

fn collect_days(
    vault: &Vault,
    from: &str,
    to: &str,
    task_filter: Option<&str>,
    now: i64,
) -> Result<Vec<AnalyticsDay>> {
    let mut days = Vec::new();
    let mut cursor = from.to_string();
    loop {
        let daily = vault.inspect_day(&cursor, now)?;
        let mut planned = 0;
        let mut tracked = 0;
        let mut completed = 0;
        let mut skipped = 0;
        let mut scheduled = 0;
        let mut slices = Vec::new();
        for record in &daily.tasks {
            if task_filter.is_some_and(|id| record.task_id != id) {
                continue;
            }
            scheduled += 1;
            let status = status_of(record);
            if status == TaskStatus::Skipped {
                skipped += 1;
            } else {
                planned += record.planned_duration * 1000;
                if status == TaskStatus::Completed {
                    completed += 1;
                }
            }
            let task_tracked = tracked_for(record, now)?;
            tracked += task_tracked;
            slices.push(AnalyticsTaskSlice {
                task_id: record.task_id.clone(),
                title: record.title.clone(),
                color: record.color.clone(),
                tracked_ms: task_tracked,
            });
        }
        days.push(AnalyticsDay {
            date: cursor.clone(),
            planned_ms: planned,
            tracked_ms: tracked,
            completed,
            scheduled,
            skipped,
            tasks: slices,
        });
        if cursor == to {
            break;
        }
        cursor = shift_date(&cursor, 1)?;
    }
    Ok(days)
}

fn summarize(days: &[AnalyticsDay], span: i64) -> AnalyticsSummary {
    let mut tracked = 0;
    let mut planned = 0;
    let mut completed = 0;
    let mut scheduled = 0;
    let mut skipped = 0;
    let mut overtime = 0;
    for day in days {
        tracked += day.tracked_ms;
        planned += day.planned_ms;
        completed += day.completed;
        scheduled += day.scheduled - day.skipped;
        skipped += day.skipped;
        overtime += (day.tracked_ms - day.planned_ms).max(0);
    }
    let remaining = (planned - tracked).max(0);
    let completion_ratio = if scheduled <= 0 {
        0.0
    } else {
        completed as f64 / scheduled as f64
    };
    AnalyticsSummary {
        tracked_ms: tracked,
        planned_ms: planned,
        remaining_ms: remaining,
        completed,
        scheduled,
        skipped,
        completion_ratio,
        average_daily_ms: if span <= 0 { 0 } else { tracked / span },
        overtime_ms: overtime,
    }
}

fn summarize_tasks(
    vault: &Vault,
    from: &str,
    to: &str,
    task_filter: Option<&str>,
    now: i64,
) -> Result<Vec<AnalyticsTask>> {
    #[derive(Default)]
    struct Acc {
        title: String,
        icon: String,
        color: String,
        planned: i64,
        tracked: i64,
        completed: i64,
        scheduled: i64,
        skipped: i64,
        sessions: i64,
        last_status: String,
    }
    let mut map: HashMap<String, Acc> = HashMap::new();
    let mut cursor = from.to_string();
    loop {
        let daily = vault.inspect_day(&cursor, now)?;
        for record in daily.tasks {
            if task_filter.is_some_and(|id| record.task_id != id) {
                continue;
            }
            let status = status_of(&record);
            let entry = map.entry(record.task_id.clone()).or_default();
            entry.title = record.title.clone();
            entry.icon = record.icon.clone();
            entry.color = record.color.clone();
            entry.scheduled += 1;
            entry.sessions += record.sessions.len() as i64;
            entry.tracked += tracked_for(&record, now)?;
            entry.last_status = status.as_str().to_string();
            if status == TaskStatus::Skipped {
                entry.skipped += 1;
            } else {
                entry.planned += record.planned_duration * 1000;
                if status == TaskStatus::Completed {
                    entry.completed += 1;
                }
            }
        }
        if cursor == to {
            break;
        }
        cursor = shift_date(&cursor, 1)?;
    }
    let mut result: Vec<_> = map
        .into_iter()
        .map(|(task_id, acc)| {
            let denom = (acc.scheduled - acc.skipped).max(0);
            AnalyticsTask {
                task_id,
                title: acc.title,
                icon: acc.icon,
                color: acc.color,
                planned_ms: acc.planned,
                tracked_ms: acc.tracked,
                difference_ms: acc.tracked - acc.planned,
                completed_days: acc.completed,
                scheduled_days: acc.scheduled,
                skipped_days: acc.skipped,
                sessions: acc.sessions,
                consistency: if denom == 0 {
                    0.0
                } else {
                    acc.completed as f64 / denom as f64
                },
                status: acc.last_status,
            }
        })
        .collect();
    result.sort_by_key(|task| std::cmp::Reverse(task.tracked_ms));
    Ok(result)
}

fn collect_timeline(
    vault: &Vault,
    from: &str,
    to: &str,
    task_filter: Option<&str>,
    now: i64,
) -> Result<Vec<TimelineSegment>> {
    let mut segments = Vec::new();
    let mut cursor = from.to_string();
    loop {
        let daily = vault.inspect_day(&cursor, now)?;
        for record in daily.tasks {
            if task_filter.is_some_and(|id| record.task_id != id) {
                continue;
            }
            for session in record.sessions {
                let started = iso_to_ms(&session.started_at)?;
                let ended = match session.ended_at {
                    Some(value) => iso_to_ms(&value)?,
                    None => now,
                };
                if ended > started {
                    segments.push(TimelineSegment {
                        task_id: record.task_id.clone(),
                        title: record.title.clone(),
                        color: record.color.clone(),
                        started_at: started,
                        ended_at: ended,
                    });
                }
            }
        }
        if cursor == to {
            break;
        }
        cursor = shift_date(&cursor, 1)?;
    }
    segments.sort_by_key(|segment| segment.started_at);
    Ok(segments)
}

fn tracked_for(record: &DailyTaskRecord, now: i64) -> Result<i64> {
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

fn resolve_range(
    range: AnalyticsRange,
    from: Option<&str>,
    to: Option<&str>,
    first_day: i64,
) -> Result<(String, String)> {
    let today = local_today();
    match range {
        AnalyticsRange::Today => Ok((today.clone(), today)),
        AnalyticsRange::Yesterday => {
            let yesterday = shift_date(&today, -1)?;
            Ok((yesterday.clone(), yesterday))
        }
        AnalyticsRange::ThisWeek => week_bounds(&today, first_day, 0),
        AnalyticsRange::LastWeek => week_bounds(&today, first_day, -1),
        AnalyticsRange::ThisMonth => month_of(&today),
        AnalyticsRange::Last30Days => Ok((shift_date(&today, -29)?, today)),
        AnalyticsRange::Custom => {
            let start = from.unwrap_or(&today).to_string();
            let end = to.unwrap_or(&today).to_string();
            parse_date(&start)?;
            parse_date(&end)?;
            if start > end {
                Ok((end, start))
            } else {
                Ok((start, end))
            }
        }
    }
}

fn week_bounds(today: &str, first_day: i64, offset_weeks: i64) -> Result<(String, String)> {
    let date = parse_date(today)?;
    let weekday = date.weekday().num_days_from_monday() as i64;
    let first = if first_day == 0 { 6 } else { first_day - 1 };
    let delta = (weekday - first + 7) % 7;
    let start = shift_date(today, -delta + offset_weeks * 7)?;
    let end = shift_date(&start, 6)?;
    Ok((start, end))
}

fn month_of(today: &str) -> Result<(String, String)> {
    let date = parse_date(today)?;
    crate::timeutil::month_bounds(date.year(), date.month())
}

fn day_count(from: &str, to: &str) -> Result<i64> {
    let start = parse_date(from)?;
    let end = parse_date(to)?;
    Ok((end - start).num_days() + 1)
}

fn heat_level(tracked_ms: i64) -> i64 {
    let minutes = tracked_ms / 60_000;
    match minutes {
        0 => 0,
        1..=29 => 1,
        30..=89 => 2,
        90..=179 => 3,
        _ => 4,
    }
}

fn day_success(day: &AnalyticsDay) -> bool {
    day.scheduled > day.skipped && day.completed > 0 && day.completed + day.skipped >= day.scheduled
}

fn streaks(days: &[AnalyticsDay]) -> (i64, i64) {
    let mut longest = 0;
    let mut current_run = 0;
    for day in days {
        if day_success(day) {
            current_run += 1;
            longest = longest.max(current_run);
        } else {
            current_run = 0;
        }
    }
    let mut current = 0;
    for day in days.iter().rev() {
        if day_success(day) {
            current += 1;
        } else if day.date == local_today() && day.completed == 0 {
            continue;
        } else {
            break;
        }
    }
    (current, longest)
}
