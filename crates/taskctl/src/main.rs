use std::io::{self, Write};
use std::process::ExitCode;
use std::sync::mpsc;
use std::time::Duration;

use clap::{Parser, Subcommand};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tracker_core::{format_hms, local_today, Tracker};

#[derive(Parser)]
#[command(
    name = "taskctl",
    version,
    about = "Control the local Task Tracker timer"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start a task by id
    Start { task_id: String },
    /// Pause the running task
    Pause,
    /// Resume the active paused task
    Resume,
    /// Pause if running, otherwise resume the active task
    Toggle,
    /// Stop the timer and clear the active task
    Stop,
    /// Pause the current task and start the next incomplete task
    Next,
    /// Pause the current task and start the previous incomplete task
    Prev,
    /// Stop the timer and complete the active task
    Complete,
    /// Print the current timer status
    Status,
    /// List tasks for today, or for a given date
    List {
        #[arg(long)]
        date: Option<String>,
    },
    /// Print Waybar JSON
    Waybar {
        /// Continuously emit newline-delimited JSON
        #[arg(long)]
        watch: bool,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("taskctl: {err}");
            ExitCode::from(1)
        }
    }
}

fn run() -> tracker_core::Result<()> {
    let cli = Cli::parse();
    let tracker = Tracker::open_default()?;

    match cli.command {
        Commands::Start { task_id } => {
            let snap = tracker.start_task(&task_id)?;
            print_status(&snap);
        }
        Commands::Pause => print_status(&tracker.pause()?),
        Commands::Resume => print_status(&tracker.resume()?),
        Commands::Toggle => print_status(&tracker.toggle()?),
        Commands::Stop => print_status(&tracker.stop()?),
        Commands::Next => print_status(&tracker.next_task()?),
        Commands::Prev => print_status(&tracker.prev_task()?),
        Commands::Complete => print_status(&tracker.complete_active()?),
        Commands::Status => print_status(&tracker.snapshot()?),
        Commands::List { date } => {
            let date = date.unwrap_or_else(local_today);
            let tasks = tracker.list_tasks(&date)?;
            if tasks.is_empty() {
                println!("No tasks for {date}");
            } else {
                for task in tasks {
                    println!(
                        "{}  {:<10}  {}  planned {}  tracked {}",
                        task.id,
                        task.status.as_str(),
                        task.title,
                        format_hms(task.planned_duration_ms),
                        format_hms(task.tracked_duration_ms)
                    );
                }
            }
        }
        Commands::Waybar { watch } => {
            if watch {
                watch_waybar(&tracker)?;
            } else {
                print_waybar(&tracker)?;
            }
        }
    }
    Ok(())
}

fn print_status(snap: &tracker_core::TimerSnapshot) {
    match (&snap.active_task, snap.status) {
        (Some(task), status) => {
            println!(
                "{}  {}  {}",
                status_label(status),
                task.title,
                format_hms(snap.elapsed_ms)
            );
        }
        (None, _) => println!("idle"),
    }
}

fn status_label(status: tracker_core::TimerStatus) -> &'static str {
    match status {
        tracker_core::TimerStatus::Idle => "idle",
        tracker_core::TimerStatus::Running => "running",
        tracker_core::TimerStatus::Paused => "paused",
    }
}

fn print_waybar(tracker: &Tracker) -> tracker_core::Result<()> {
    let output = tracker.waybar_output()?;
    println!("{}", serde_json::to_string(&output)?);
    Ok(())
}

fn watch_waybar(tracker: &Tracker) -> tracker_core::Result<()> {
    let vault = tracker.vault_path()?;
    let (tx, rx) = mpsc::channel();
    let mut watcher = RecommendedWatcher::new(
        move |result| {
            let _ = tx.send(result);
        },
        notify::Config::default(),
    )
    .map_err(|err| tracker_core::Error::validation(err.to_string()))?;

    watcher
        .watch(&vault, RecursiveMode::Recursive)
        .map_err(|err| tracker_core::Error::validation(err.to_string()))?;

    let mut last_revision = tracker.revision()?;
    let mut last_payload = String::new();
    emit_if_changed(tracker, &mut last_payload)?;

    loop {
        let running = tracker.snapshot()?.status == tracker_core::TimerStatus::Running;
        let timeout = if running {
            Duration::from_secs(1)
        } else {
            Duration::from_secs(30)
        };

        match rx.recv_timeout(timeout) {
            Ok(Ok(event)) => {
                if matches!(
                    event.kind,
                    EventKind::Modify(_)
                        | EventKind::Create(_)
                        | EventKind::Remove(_)
                        | EventKind::Any
                ) {
                    last_revision = tracker.revision()?;
                    emit_if_changed(tracker, &mut last_payload)?;
                }
            }
            Ok(Err(_)) | Err(mpsc::RecvTimeoutError::Timeout) => {
                let revision = tracker.revision()?;
                if revision != last_revision || running {
                    last_revision = revision;
                    emit_if_changed(tracker, &mut last_payload)?;
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }

        while rx.try_recv().is_ok() {}
        if tracker.revision()? != last_revision {
            last_revision = tracker.revision()?;
            emit_if_changed(tracker, &mut last_payload)?;
        }
    }
    Ok(())
}

fn emit_if_changed(tracker: &Tracker, last_payload: &mut String) -> tracker_core::Result<()> {
    let output = tracker.waybar_output()?;
    let payload = serde_json::to_string(&output)?;
    let running = tracker.snapshot()?.status == tracker_core::TimerStatus::Running;
    if running || payload != *last_payload {
        let mut stdout = io::stdout();
        writeln!(stdout, "{payload}")?;
        stdout.flush()?;
        *last_payload = payload;
    }
    Ok(())
}
