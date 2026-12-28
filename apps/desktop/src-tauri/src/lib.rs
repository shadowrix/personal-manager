mod commands;

use std::thread;
use std::time::Duration;

use tauri::{Emitter, Manager};
use tracker_core::Tracker;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    {
        glib::set_prgname(Some("task-tracker"));
    }

    let tracker = Tracker::open_default().expect("failed to open tracker vault");

    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }));
    }

    builder
        .plugin(tauri_plugin_notification::init())
        .manage(AppState { tracker })
        .invoke_handler(tauri::generate_handler![
            commands::list_tasks,
            commands::list_definitions,
            commands::search_tasks,
            commands::get_task,
            commands::create_task,
            commands::update_task,
            commands::delete_task,
            commands::archive_task,
            commands::skip_task,
            commands::duplicate_task,
            commands::move_task,
            commands::copy_task,
            commands::reorder_tasks,
            commands::complete_task,
            commands::reopen_task,
            commands::reset_tracked_time,
            commands::timer_snapshot,
            commands::start_task,
            commands::pause_timer,
            commands::resume_timer,
            commands::stop_timer,
            commands::toggle_timer,
            commands::next_task,
            commands::prev_task,
            commands::complete_active,
            commands::day_summary,
            commands::today_tracked,
            commands::list_time_entries,
            commands::update_time_entry,
            commands::pending_recovery,
            commands::apply_recovery,
            commands::take_overtime_notification,
            commands::get_settings,
            commands::update_settings,
            commands::daily_notes,
            commands::set_daily_notes,
            commands::calendar_month,
            commands::analytics,
            commands::invalid_files,
            commands::vault_revision,
            commands::local_today,
            commands::app_version,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            thread::spawn(move || watch_external_changes(handle));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Task Tracker");
}

fn watch_external_changes(app: tauri::AppHandle) {
    let mut last_revision = {
        let state = app.state::<AppState>();
        state.tracker.revision().unwrap_or(0)
    };

    loop {
        thread::sleep(Duration::from_millis(400));
        let revision = {
            let state = app.state::<AppState>();
            state.tracker.revision().unwrap_or(last_revision)
        };
        if revision != last_revision {
            last_revision = revision;
            let _ = app.emit("tracker://changed", revision);
        }

        let overtime_title = {
            let state = app.state::<AppState>();
            state.tracker.take_overtime_notification().ok().flatten()
        };
        if let Some(title) = overtime_title {
            let settings = {
                let state = app.state::<AppState>();
                state.tracker.get_settings().ok()
            };
            if settings.is_some_and(|value| value.notifications_enabled) {
                use tauri_plugin_notification::NotificationExt;
                let _ = app
                    .notification()
                    .builder()
                    .title("Planned duration reached")
                    .body(format!("{title} is now in overtime. Tracking continues."))
                    .show();
            }
        }
    }
}
