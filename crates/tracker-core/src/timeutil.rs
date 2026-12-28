use chrono::{DateTime, Local, NaiveDate, TimeZone, Utc};

use crate::error::{Error, Result};

pub fn now_ms() -> i64 {
    Utc::now().timestamp_millis()
}

pub fn local_today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn parse_date(date: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map_err(|_| Error::validation(format!("invalid date '{date}', expected YYYY-MM-DD")))
}

pub fn format_date(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

pub fn shift_date(date: &str, days: i64) -> Result<String> {
    let parsed = parse_date(date)?;
    let shifted = if days >= 0 {
        parsed
            .checked_add_signed(chrono::Duration::days(days))
            .ok_or_else(|| Error::validation("date overflow"))?
    } else {
        parsed
            .checked_sub_signed(chrono::Duration::days(-days))
            .ok_or_else(|| Error::validation("date overflow"))?
    };
    Ok(format_date(shifted))
}

pub fn local_date_of(timestamp_ms: i64) -> Result<String> {
    let utc = ms_to_utc(timestamp_ms)?;
    Ok(utc.with_timezone(&Local).format("%Y-%m-%d").to_string())
}

pub fn local_day_bounds_ms(date: &str) -> Result<(i64, i64)> {
    let day = parse_date(date)?;
    let start = local_midnight_ms(day)?;
    let next = day
        .succ_opt()
        .ok_or_else(|| Error::validation("date overflow"))?;
    Ok((start, local_midnight_ms(next)?))
}

fn local_midnight_ms(date: NaiveDate) -> Result<i64> {
    let naive = date
        .and_hms_opt(0, 0, 0)
        .ok_or_else(|| Error::validation("invalid local midnight"))?;
    match Local.from_local_datetime(&naive) {
        chrono::LocalResult::Single(dt) => Ok(dt.timestamp_millis()),
        chrono::LocalResult::Ambiguous(earliest, _) => Ok(earliest.timestamp_millis()),
        chrono::LocalResult::None => {
            for minute in 1..(24 * 60) {
                let candidate = naive + chrono::Duration::minutes(minute);
                if let chrono::LocalResult::Single(dt) = Local.from_local_datetime(&candidate) {
                    return Ok(dt.timestamp_millis());
                }
            }
            Err(Error::validation("could not resolve local midnight"))
        }
    }
}

pub fn overlap_ms(start: i64, end: i64, range_start: i64, range_end: i64) -> i64 {
    let from = start.max(range_start);
    let to = end.min(range_end);
    (to - from).max(0)
}

pub fn format_hms(ms: i64) -> String {
    let sign = if ms < 0 { "-" } else { "" };
    let total_seconds = ms.unsigned_abs() / 1000;
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    format!("{sign}{hours:02}:{minutes:02}:{seconds:02}")
}

pub fn format_hm(ms: i64) -> String {
    let total_minutes = (ms.max(0) / 1000) / 60;
    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;
    if hours == 0 {
        format!("{minutes}m")
    } else if minutes == 0 {
        format!("{hours}h")
    } else {
        format!("{hours}h {minutes}m")
    }
}

pub fn weekday_name(date: &str) -> Result<String> {
    let day = parse_date(date)?;
    Ok(day.format("%A, %B %-d").to_string())
}

pub fn ms_to_iso(ms: i64) -> Result<String> {
    Ok(ms_to_utc(ms)?.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

pub fn iso_to_ms(value: &str) -> Result<i64> {
    if value.trim().is_empty() {
        return Err(Error::validation("timestamp is empty"));
    }
    if let Ok(ms) = value.parse::<i64>() {
        return Ok(ms);
    }
    let parsed = DateTime::parse_from_rfc3339(value)
        .or_else(|_| DateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%SZ"))
        .map_err(|_| Error::validation(format!("invalid timestamp '{value}'")))?;
    Ok(parsed.timestamp_millis())
}

fn ms_to_utc(ms: i64) -> Result<DateTime<Utc>> {
    Utc.timestamp_millis_opt(ms)
        .single()
        .ok_or_else(|| Error::validation("invalid timestamp"))
}

pub fn month_bounds(year: i32, month: u32) -> Result<(String, String)> {
    let start = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| Error::validation("invalid month"))?;
    let end = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .ok_or_else(|| Error::validation("invalid month"))?;
    Ok((format_date(start), format_date(end.pred_opt().unwrap())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_hms() {
        assert_eq!(format_hms(0), "00:00:00");
        assert_eq!(format_hms(3_661_000), "01:01:01");
    }

    #[test]
    fn iso_roundtrip() {
        let iso = ms_to_iso(1_767_000_000_000).unwrap();
        assert_eq!(iso_to_ms(&iso).unwrap(), 1_767_000_000_000);
    }
}
