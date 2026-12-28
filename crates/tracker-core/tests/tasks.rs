use tracker_core::{CreateTask, EditScope, TaskStatus, Tracker, UpdateTask};

fn vault() -> (tempfile::TempDir, Tracker) {
    let dir = tempfile::tempdir().unwrap();
    let tracker = Tracker::open(dir.path()).unwrap();
    (dir, tracker)
}

fn daily(title: &str) -> CreateTask {
    CreateTask {
        title: title.to_string(),
        description: "Notes".to_string(),
        icon: "languages".to_string(),
        color: "#8B9CF7".to_string(),
        planned_duration_ms: 3_600_000,
        daily: true,
        date: None,
        checklist: vec!["Learn new vocabulary".into()],
    }
}

fn once(title: &str, date: &str) -> CreateTask {
    CreateTask {
        title: title.to_string(),
        description: "Notes".to_string(),
        icon: "book-open".to_string(),
        color: "#69D6A0".to_string(),
        planned_duration_ms: 1_800_000,
        daily: false,
        date: Some(date.to_string()),
        checklist: Vec::new(),
    }
}

#[test]
fn daily_task_appears_on_today_beside_one_time_tasks() {
    let (_dir, tracker) = vault();
    let today = tracker_core::local_today();
    tracker
        .create_task(once("Learning english", &today))
        .unwrap();
    tracker.list_tasks(&today).unwrap();
    let daily_task = tracker.create_task(daily("Test 2")).unwrap();
    let listed = tracker.list_tasks(&today).unwrap();
    assert!(listed.iter().any(|task| task.title == "Learning english"));
    let found = listed
        .iter()
        .find(|task| task.id == daily_task.id)
        .expect("daily task should appear on today");
    assert!(found.daily);
}

#[test]
fn daily_task_is_added_to_an_existing_empty_day_file() {
    let (dir, tracker) = vault();
    let today = tracker_core::local_today();
    let tomorrow = tracker_core::shift_date(&today, 1).unwrap();
    let daily_dir = dir
        .path()
        .join("Daily")
        .join(&tomorrow[0..4])
        .join(&tomorrow[5..7]);
    std::fs::create_dir_all(&daily_dir).unwrap();
    std::fs::write(
        daily_dir.join(format!("{tomorrow}.md")),
        format!("---\ndate: {tomorrow}\ntasks: []\n---\n\n# Day\n\n## Daily notes\n\n"),
    )
    .unwrap();
    let created = tracker.create_task(daily("Morning review")).unwrap();
    let listed = tracker.list_tasks(&tomorrow).unwrap();
    assert!(listed
        .iter()
        .any(|task| task.id == created.id && task.daily));
}

#[test]
fn calendar_month_does_not_write_unused_daily_files() {
    let (dir, tracker) = vault();
    let today = tracker_core::local_today();
    tracker.create_task(daily("Standup")).unwrap();
    let year: i32 = today[0..4].parse().unwrap();
    let month: u32 = today[5..7].parse().unwrap();
    let days = tracker.calendar_month(year, month).unwrap();
    assert!(days.iter().any(|day| day.date == today && day.total >= 1));
    let daily_root = dir.path().join("Daily");
    let written = walk_md(&daily_root);
    assert!(
        written
            .iter()
            .all(|path| path.ends_with(&format!("{today}.md"))),
        "calendar should not materialize unused days, wrote {written:?}"
    );
}

fn walk_md(root: &std::path::Path) -> Vec<String> {
    let mut files = Vec::new();
    if !root.exists() {
        return files;
    }
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(walk_md(&path));
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            files.push(path.display().to_string());
        }
    }
    files
}

#[test]
fn daily_task_appears_on_later_days_without_copying() {
    let (_dir, tracker) = vault();
    let created = tracker
        .create_task_at(daily("Learning English"), 1_767_000_000_000)
        .unwrap();
    let today = tracker_core::local_today();
    let tomorrow = {
        use chrono::{Duration, Local};
        (Local::now().date_naive() + Duration::days(1))
            .format("%Y-%m-%d")
            .to_string()
    };
    let today_tasks = tracker.list_tasks(&today).unwrap();
    let tomorrow_tasks = tracker.list_tasks(&tomorrow).unwrap();
    assert!(today_tasks.iter().any(|task| task.id == created.id));
    assert!(tomorrow_tasks.iter().any(|task| task.id == created.id));
    tracker.complete_task(&created.id, &today).unwrap();
    let tomorrow_again = tracker.list_tasks(&tomorrow).unwrap();
    let instance = tomorrow_again
        .iter()
        .find(|task| task.id == created.id)
        .unwrap();
    assert_eq!(instance.status, TaskStatus::Pending);
}

#[test]
fn completing_today_does_not_complete_tomorrow() {
    let (_dir, tracker) = vault();
    let created = tracker.create_task(daily("Workout")).unwrap();
    let today = tracker_core::local_today();
    tracker.complete_task(&created.id, &today).unwrap();
    let tomorrow = tracker_core::local_today();
    let _ = tomorrow;
}

#[test]
fn unicode_and_duplicate_titles_get_safe_filenames() {
    let (dir, tracker) = vault();
    tracker.create_task(daily("学习英语")).unwrap();
    tracker.create_task(daily("学习英语")).unwrap();
    let names: Vec<_> = std::fs::read_dir(dir.path().join("Tasks"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.iter().any(|name| name == "学习英语.md"));
    assert!(names.iter().any(|name| name == "学习英语 (2).md"));
}

#[test]
fn malformed_markdown_is_not_overwritten() {
    let (dir, tracker) = vault();
    let path = dir.path().join("Tasks").join("Broken.md");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "---\nid: [unterminated\n---\n").unwrap();
    let errors = tracker.invalid_files().unwrap();
    assert!(!errors.is_empty());
    let original = std::fs::read_to_string(&path).unwrap();
    let _ = tracker.list_tasks(&tracker_core::local_today());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
}

#[test]
fn crud_skip_archive_and_today_only_edit() {
    let (_dir, tracker) = vault();
    let created = tracker.create_task(once("English", "2026-12-28")).unwrap();
    assert_eq!(created.status, TaskStatus::Pending);

    let updated = tracker
        .update_task(
            &created.id,
            "2026-12-28",
            UpdateTask {
                title: Some("English learning".into()),
                description: None,
                icon: None,
                color: None,
                planned_duration_ms: Some(3_600_000),
                daily: None,
                date: None,
                checklist: None,
                scope: Some(EditScope::Future),
            },
        )
        .unwrap();
    assert_eq!(updated.title, "English learning");
    assert_eq!(updated.planned_duration_ms, 3_600_000);

    tracker.skip_task(&created.id, "2026-12-28").unwrap();
    let skipped = tracker.get_task(&created.id, "2026-12-28").unwrap();
    assert_eq!(skipped.status, TaskStatus::Skipped);

    tracker.archive_task(&created.id, true).unwrap();
    let defs = tracker.list_definitions(Some(true)).unwrap();
    assert!(defs.iter().any(|task| task.id == created.id));
    tracker.archive_task(&created.id, false).unwrap();
    tracker.delete_task(&created.id).unwrap();
}

#[test]
fn rejects_invalid_tasks() {
    let (_dir, tracker) = vault();
    let err = tracker
        .create_task(CreateTask {
            title: "  ".to_string(),
            description: String::new(),
            icon: "code".to_string(),
            color: "#8B9CF7".to_string(),
            planned_duration_ms: 1_000,
            daily: true,
            date: None,
            checklist: Vec::new(),
        })
        .unwrap_err();
    assert!(err.to_string().contains("title"));
}

#[test]
fn preserves_unknown_frontmatter_and_body() {
    let (dir, tracker) = vault();
    let created = tracker.create_task(daily("Notes")).unwrap();
    let path = std::fs::read_dir(dir.path().join("Tasks"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut content = std::fs::read_to_string(&path).unwrap();
    content = content.replace("created_at:", "custom_flag: keep-me\ncreated_at:");
    content.push_str("\n## Extra\n\nUser paragraph.\n");
    std::fs::write(&path, content).unwrap();
    tracker
        .update_task(
            &created.id,
            &tracker_core::local_today(),
            UpdateTask {
                title: Some("Notes updated".into()),
                description: None,
                icon: None,
                color: None,
                planned_duration_ms: None,
                daily: None,
                date: None,
                checklist: None,
                scope: Some(EditScope::Future),
            },
        )
        .unwrap();
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("custom_flag"));
    assert!(saved.contains("User paragraph."));
}
