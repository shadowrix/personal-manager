use crate::error::Result;
use crate::models::{TimerStatus, WaybarOutput};
use crate::timeutil::format_hms;
use crate::vault::Vault;

impl Vault {
    pub fn waybar_output(&mut self, now: i64) -> Result<WaybarOutput> {
        let snap = self.snapshot(now)?;
        let settings = self.get_settings()?;
        let Some(task) = snap.active_task else {
            return Ok(WaybarOutput {
                text: if settings.waybar_nerd_font {
                    "󰄬".into()
                } else {
                    "idle".into()
                },
                tooltip: "No active task".into(),
                class: "idle".into(),
                percentage: 0,
            });
        };

        let glyph = if settings.waybar_show_icon {
            if settings.waybar_nerd_font {
                nerd_glyph(&task.icon).to_string()
            } else {
                "•".into()
            }
        } else {
            String::new()
        };
        let title = truncate(&task.title, settings.waybar_title_length as usize);
        let time = format_hms(snap.elapsed_ms);
        let class = if snap.status == TimerStatus::Running && snap.overtime_ms > 0 {
            "overtime"
        } else if snap.status == TimerStatus::Running {
            "running"
        } else if snap.status == TimerStatus::Paused {
            "paused"
        } else {
            "idle"
        };
        let status_glyph = if settings.waybar_nerd_font {
            match class {
                "paused" => "󰏤 ",
                "overtime" => "󰔛 ",
                _ => "",
            }
        } else {
            match class {
                "paused" => "paused ",
                "overtime" => "overtime ",
                _ => "",
            }
        };
        let text = format!("{status_glyph}{glyph} {title} {time}")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let tooltip = format!(
            "{}\n{} / {}\n{}",
            task.title,
            format_hms(snap.elapsed_ms),
            format_hms(snap.planned_ms),
            class
        );
        Ok(WaybarOutput {
            text,
            tooltip,
            class: class.into(),
            percentage: (snap.progress * 100.0).round().clamp(0.0, 100.0) as i64,
        })
    }
}

fn truncate(value: &str, max: usize) -> String {
    if max == 0 || value.chars().count() <= max {
        return value.to_string();
    }
    let mut out: String = value.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

pub fn nerd_glyph(icon: &str) -> &'static str {
    match icon {
        "code" | "terminal" | "braces" => "󰨞",
        "laptop" | "monitor" => "󰍹",
        "database" | "server" => "󰆼",
        "git-branch" | "git-pull-request" => "󰘬",
        "bug" => "󰨰",
        "cpu" | "network" => "󰘚",
        "briefcase" | "presentation" => "󰃖",
        "brain-circuit" | "brain" => "󰧑",
        "graduation-cap" | "school" => "󰑴",
        "book" | "book-open" | "library" | "notebook" => "󰂺",
        "languages" | "speech" => "󰗊",
        "pencil" => "󰏫",
        "calculator" => "󰃬",
        "microscope" | "flask-conical" => "󰍛",
        "lightbulb" => "󰌵",
        "headphones" => "󰋋",
        "dumbbell" | "weight" => "󰛴",
        "heart" | "heart-pulse" | "activity" => "󰋑",
        "bike" => "󰂳",
        "footprints" => "󰖃",
        "apple" | "salad" => "󰀸",
        "pill" | "stethoscope" => "󰨸",
        "bed" | "moon" => "󰖔",
        "sun" => "󰖙",
        "timer" | "clock" => "󰔛",
        "wallet" | "banknote" | "landmark" | "piggy-bank" => "󰄔",
        "chart-line" | "chart-column" | "trending-up" => "󰄧",
        "gamepad-2" => "󰊴",
        "clapperboard" | "film" => "󰿎",
        "music" => "󰎈",
        "camera" => "󰄀",
        "utensils" | "cooking-pot" => "󰄛",
        "shopping-cart" | "shopping-bag" => "󰄖",
        "house" => "󰋜",
        "car" => "󰄋",
        "plane" => "󰀝",
        "bus" | "train-front" => "󰃧",
        "target" | "goal" => "󰓾",
        "phone" => "󰏲",
        "mail" => "󰇮",
        "users" | "messages-square" => "󰭹",
        "star" => "󰓎",
        "flag" => "󰈻",
        "bookmark" => "󰃀",
        "calendar" => "󰃭",
        "circle-check" | "check" => "󰄬",
        _ => "󰄬",
    }
}
