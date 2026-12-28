use tracker_core::{CreateTask, RecoveryAction, TaskStatus, TimerStatus, Tracker};

fn vault() -> (tempfile::TempDir, Tracker) {
    let dir = tempfile::tempdir().unwrap();
    let tracker = Tracker::open(dir.path()).unwrap();
    (dir, tracker)
}

fn sample_task(title: &str, date: &str, planned_ms: i64) -> CreateTask {
    CreateTask {
        title: title.to_string(),
        description: String::new(),
        icon: "code".to_string(),
        color: "#8B9CF7".to_string(),
        planned_duration_ms: planned_ms,
        daily: false,
        date: Some(date.to_string()),
        checklist: Vec::new(),
    }
}

#[test]
fn start_pause_resume_stop_accumulate_from_timestamps() {
    let (_dir, tracker) = vault();
    let date = "2026-12-28";
    let task = tracker
        .create_task_at(sample_task("Development", date, 7_200_000), 1_000)
        .unwrap();

    let started = tracker.start_task_at(&task.id, 10_000).unwrap();
    assert_eq!(started.status, TimerStatus::Running);
    assert_eq!(started.elapsed_ms, 0);

    let paused = tracker.pause_at(70_000).unwrap();
    assert_eq!(paused.status, TimerStatus::Paused);
    assert_eq!(paused.elapsed_ms, 60_000);

    let resumed = tracker.resume_at(100_000).unwrap();
    assert_eq!(resumed.status, TimerStatus::Running);
    assert_eq!(resumed.elapsed_ms, 60_000);

    let later = tracker.snapshot_at(130_000).unwrap();
    assert_eq!(later.elapsed_ms, 90_000);

    let stopped = tracker.stop_at(160_000).unwrap();
    assert_eq!(stopped.status, TimerStatus::Idle);
    assert!(stopped.active_task.is_none());

    let view = tracker.list_tasks_at(date, 160_000).unwrap();
    assert_eq!(view[0].tracked_duration_ms, 120_000);
    assert_eq!(view[0].status, TaskStatus::Stopped);
}

#[test]
fn starting_another_task_pauses_the_running_one() {
    let (_dir, tracker) = vault();
    let date = "2026-12-28";
    let first = tracker
        .create_task_at(sample_task("One", date, 3_600_000), 1_000)
        .unwrap();
    let second = tracker
        .create_task_at(sample_task("Two", date, 3_600_000), 1_000)
        .unwrap();

    tracker.start_task_at(&first.id, 10_000).unwrap();
    tracker.start_task_at(&second.id, 40_000).unwrap();

    let tasks = tracker.list_tasks_at(date, 40_000).unwrap();
    let one = tasks.iter().find(|task| task.id == first.id).unwrap();
    let two = tasks.iter().find(|task| task.id == second.id).unwrap();
    assert_eq!(one.status, TaskStatus::Paused);
    assert_eq!(one.tracked_duration_ms, 30_000);
    assert_eq!(two.status, TaskStatus::Running);
}

#[test]
fn next_and_prev_follow_task_order() {
    let (_dir, tracker) = vault();
    let date = tracker_core::local_today();
    let first = tracker
        .create_task_at(sample_task("One", &date, 3_600_000), 1_000)
        .unwrap();
    let second = tracker
        .create_task_at(sample_task("Two", &date, 3_600_000), 1_000)
        .unwrap();
    let third = tracker
        .create_task_at(sample_task("Three", &date, 3_600_000), 1_000)
        .unwrap();

    tracker.start_task_at(&second.id, 10_000).unwrap();
    let next = tracker.next_task_at(20_000).unwrap();
    assert_eq!(next.active_task.unwrap().id, third.id);

    let prev = tracker.prev_task_at(30_000).unwrap();
    assert_eq!(prev.active_task.unwrap().id, second.id);

    tracker.start_task_at(&first.id, 40_000).unwrap();
    let unchanged = tracker.prev_task_at(50_000).unwrap();
    assert_eq!(unchanged.active_task.unwrap().id, first.id);
    assert_eq!(unchanged.status, TimerStatus::Running);
}

#[test]
fn complete_stops_timer_and_marks_task() {
    let (_dir, tracker) = vault();
    let date = "2026-12-28";
    let task = tracker
        .create_task_at(sample_task("Done", date, 3_600_000), 1_000)
        .unwrap();
    tracker.start_task_at(&task.id, 10_000).unwrap();
    let snap = tracker.complete_active_at(25_000).unwrap();
    assert_eq!(snap.status, TimerStatus::Idle);
    let view = tracker.list_tasks_at(date, 25_000).unwrap();
    assert_eq!(view[0].status, TaskStatus::Completed);
    assert_eq!(view[0].tracked_duration_ms, 15_000);
}

#[test]
fn midnight_crossing_splits_daily_tracked_time() {
    let (_dir, tracker) = vault();
    let date = "2026-12-28";
    let task = tracker
        .create_task_at(sample_task("Night", "2026-12-27", 3_600_000), 1_000)
        .unwrap();
    let start = chrono_midnight(date) - 30 * 60_000;
    tracker.start_task_at(&task.id, start).unwrap();
    tracker
        .pause_at(chrono_midnight(date) + 45 * 60_000)
        .unwrap();

    let summary_prev = tracker
        .day_summary_at("2026-12-27", chrono_midnight(date) + 3_600_000)
        .unwrap();
    let summary_day = tracker
        .day_summary_at(date, chrono_midnight(date) + 3_600_000)
        .unwrap();
    assert_eq!(summary_prev.tracked_ms, 30 * 60_000);
    assert_eq!(summary_day.tracked_ms, 45 * 60_000);
}

fn chrono_midnight(date: &str) -> i64 {
    use chrono::{Local, NaiveDate, TimeZone};
    let day = NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap();
    Local
        .from_local_datetime(&day.and_hms_opt(0, 0, 0).unwrap())
        .single()
        .unwrap()
        .timestamp_millis()
}

#[test]
fn overlapping_manual_entries_are_rejected() {
    let (_dir, tracker) = vault();
    let task = tracker
        .create_task_at(sample_task("Edit", "2026-12-28", 3_600_000), 1_000)
        .unwrap();
    tracker.start_task_at(&task.id, 10_000).unwrap();
    tracker.pause_at(20_000).unwrap();
    tracker.start_task_at(&task.id, 30_000).unwrap();
    tracker.pause_at(40_000).unwrap();

    let entries = tracker.list_time_entries(&task.id, "2026-12-28").unwrap();
    let err = tracker
        .update_time_entry(&entries[1].id, 15_000, Some(35_000))
        .unwrap_err();
    assert!(err.to_string().contains("overlap"));
}

#[test]
fn recovery_adjusts_long_running_session() {
    let (_dir, tracker) = vault();
    let today = tracker_core::local_today();
    let task = tracker
        .create_task_at(sample_task("Long", &today, 3_600_000), 1_000)
        .unwrap();
    let start = 1_000;
    tracker.start_task_at(&task.id, start).unwrap();
    let now = start + 9 * 3_600_000;
    let recovery = tracker.pending_recovery_at(now).unwrap();
    assert!(recovery.is_some());

    tracker
        .apply_recovery(RecoveryAction::Adjust {
            ended_at: start + 3_600_000,
        })
        .unwrap();
    let entries = tracker.list_time_entries(&task.id, &today).unwrap();
    assert_eq!(entries[0].ended_at, Some(start + 3_600_000));
}

#[test]
fn waybar_json_classes() {
    let (_dir, tracker) = vault();
    let idle = tracker.waybar_output_at(1_000).unwrap();
    assert_eq!(idle.class, "idle");
    let json = serde_json::to_value(&idle).unwrap();
    assert!(json.get("text").is_some());
    assert!(json.get("tooltip").is_some());
    assert!(json.get("class").is_some());
    assert!(json.get("percentage").is_some());

    let date = "2026-12-28";
    let task = tracker
        .create_task_at(sample_task("Development", date, 7_200_000), 1_000)
        .unwrap();
    tracker.start_task_at(&task.id, 10_000).unwrap();
    let running = tracker.waybar_output_at(10_000 + 3_600_000).unwrap();
    assert_eq!(running.class, "running");
    assert!(running.percentage > 0);

    tracker.pause_at(10_000 + 3_600_000).unwrap();
    let paused = tracker.waybar_output_at(10_000 + 3_600_000).unwrap();
    assert_eq!(paused.class, "paused");

    tracker.resume_at(10_000 + 3_600_000).unwrap();
    let overtime = tracker.waybar_output_at(10_000 + 8_000_000).unwrap();
    assert_eq!(overtime.class, "overtime");
}

#[test]
fn concurrent_cli_and_desktop_connections_share_state() {
    let dir = tempfile::tempdir().unwrap();
    let desktop = Tracker::open(dir.path()).unwrap();
    let cli = Tracker::open(dir.path()).unwrap();

    let task = desktop
        .create_task_at(sample_task("Shared", "2026-12-28", 3_600_000), 1_000)
        .unwrap();
    cli.start_task_at(&task.id, 5_000).unwrap();

    let snap = desktop.snapshot_at(15_000).unwrap();
    assert_eq!(snap.status, TimerStatus::Running);
    assert_eq!(snap.elapsed_ms, 10_000);

    desktop.pause_at(20_000).unwrap();
    let cli_snap = cli.snapshot_at(20_000).unwrap();
    assert_eq!(cli_snap.status, TimerStatus::Paused);
    assert_eq!(cli_snap.elapsed_ms, 15_000);
}

#[test]
fn only_one_open_entry_is_enforced() {
    let (_dir, tracker) = vault();
    let first = tracker
        .create_task_at(sample_task("A", "2026-12-28", 3_600_000), 1_000)
        .unwrap();
    let second = tracker
        .create_task_at(sample_task("B", "2026-12-28", 3_600_000), 1_000)
        .unwrap();
    tracker.start_task_at(&first.id, 10_000).unwrap();
    tracker.start_task_at(&second.id, 11_000).unwrap();
    let open: Vec<_> = tracker
        .list_time_entries(&first.id, "2026-12-28")
        .unwrap()
        .into_iter()
        .chain(tracker.list_time_entries(&second.id, "2026-12-28").unwrap())
        .filter(|entry| entry.ended_at.is_none())
        .collect();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].task_id, second.id);
}

#[test]
fn analytics_does_not_treat_unopened_days_as_completed() {
    let (_dir, tracker) = vault();
    tracker
        .create_task_at(
            CreateTask {
                title: "Learning English".into(),
                description: String::new(),
                icon: "languages".into(),
                color: "#8B9CF7".into(),
                planned_duration_ms: 3_600_000,
                daily: true,
                date: None,
                checklist: Vec::new(),
            },
            1_767_000_000_000,
        )
        .unwrap();
    let report = tracker
        .analytics(tracker_core::AnalyticsRange::Last30Days, None, None, None)
        .unwrap();
    assert!(report.summary.scheduled >= 1);
    assert_eq!(report.summary.completed, 0);
}
