use serde::{Deserialize, Serialize};
use chrono::{NaiveDate, Datelike};
use crate::raw_entry::RawTimeEntry;

#[derive(Deserialize)]
pub struct TargetInput {
    pub today: String,
    pub start_date: String,
    pub end_date: String,
    pub entries: Vec<RawTimeEntry>,
}

#[derive(Serialize)]
pub struct TargetProgress {
    pub total_hours: f64,
    pub billable_hours: f64, // Keep billable hours as well
    pub expected_hours: f64,
    pub percentage: f64,
    pub hours_diff: f64,
    /// Billable hours dated after today (e.g. PTO entered ahead of time):
    /// on the calendar, but not counted toward progress yet.
    pub scheduled_hours: f64,
    pub status: String,
    pub weekdays: i32,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Serialize, Clone)]
pub struct CleanEntry {
    pub activity: String,
    pub duration: String,
    pub duration_hours: f64,
    pub note: String,
    pub nonbillable: bool,
    pub date: Option<String>,
}

#[derive(Serialize)]
pub struct TargetResponse {
    pub progress: TargetProgress,
    pub entries: Vec<CleanEntry>,
    pub generated_at: String,
}

pub fn format_duration(hours: f64) -> String {
    let total_seconds = (hours * 3600.0).round() as i64;
    let h = total_seconds / 3600;
    let m = (total_seconds % 3600) / 60;
    let s = total_seconds % 60;
    format!("{:02}:{:02}:{:02}", h, m, s)
}

pub fn count_weekdays(start: NaiveDate, end: NaiveDate) -> i32 {
    use chrono::Weekday;
    let mut count = 0;
    let mut curr = start;
    while curr < end {
        let wd = curr.weekday();
        if wd != Weekday::Sat && wd != Weekday::Sun {
            count += 1;
        }
        match curr.succ_opt() {
            Some(next) => curr = next,
            None => break,
        }
    }
    count
}

pub fn compute_target(input: TargetInput) -> TargetResponse {
    let today = NaiveDate::parse_from_str(&input.today, "%Y-%m-%d")
        .unwrap_or_else(|_| chrono::Utc::now().naive_utc().date());
    let start_date = NaiveDate::parse_from_str(&input.start_date, "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    let end_date = NaiveDate::parse_from_str(&input.end_date, "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 1, 31).unwrap());

    // Never expect hours for days that have not arrived yet: this stops the
    // current month at today, and gives a future month no workdays at all.
    let last_counted_day = end_date.min(today);
    let eff_end = last_counted_day.succ_opt().unwrap_or(last_counted_day);

    let weekdays = count_weekdays(start_date, eff_end);

    let expected_hours = weekdays as f64 * 8.0;

    let mut total_hours = 0.0;
    let mut billable_hours = 0.0;
    let mut scheduled_hours = 0.0;
    let mut clean_entries = Vec::new();

    for entry in &input.entries {
        let hours = entry.duration_hours();
        let nonbillable = entry.is_nonbillable();
        let date_str = entry.entry_date();
        let is_scheduled = date_str
            .as_deref()
            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .is_some_and(|d| d > today);

        if is_scheduled {
            if !nonbillable {
                scheduled_hours += hours;
            }
        } else {
            total_hours += hours;
            if !nonbillable {
                billable_hours += hours;
            }
        }

        let activity_name = entry.activity.as_ref()
            .and_then(|a| a.name.clone())
            .unwrap_or_else(|| "Unknown".to_string());
        
        let note_text = entry.note.as_ref()
            .and_then(|n| n.text.clone())
            .unwrap_or_default();

        clean_entries.push(CleanEntry {
            activity: activity_name,
            duration: format_duration(hours),
            duration_hours: (hours * 100.0).round() / 100.0,
            note: note_text,
            nonbillable,
            date: date_str,
        });
    }

    let hours_diff = billable_hours - expected_hours;
    let percentage = if expected_hours > 0.0 {
        (billable_hours / expected_hours) * 100.0
    } else {
        0.0
    };

    let progress = TargetProgress {
        total_hours: (total_hours * 100.0).round() / 100.0,
        billable_hours: (billable_hours * 100.0).round() / 100.0,
        expected_hours: (expected_hours * 100.0).round() / 100.0,
        percentage: (percentage * 10.0).round() / 10.0,
        hours_diff: (hours_diff * 100.0).round() / 100.0,
        scheduled_hours: (scheduled_hours * 100.0).round() / 100.0,
        status: if hours_diff >= 0.0 { "over".to_string() } else { "under".to_string() },
        weekdays,
        start_date: input.start_date,
        end_date: input.end_date,
    };

    TargetResponse {
        progress,
        entries: clean_entries,
        generated_at: chrono::Utc::now().to_rfc3339(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Issue #15: entries dated after today (America/New_York) are scheduled
    // (e.g. PTO entered ahead of time) and must not count toward progress.

    // Early returns UTC timestamps without a zone designator.
    fn entry(started_at: &str, stopped_at: &str, nonbillable: bool) -> RawTimeEntry {
        let tags = if nonbillable { r#"[{"label": "nonbillable"}]"# } else { "[]" };
        serde_json::from_str(&format!(
            r#"{{"activity": {{"name": "Work"}}, "duration": {{"startedAt": "{}", "stoppedAt": "{}"}}, "note": {{"text": "", "tags": {}}}}}"#,
            started_at, stopped_at, tags
        ))
        .unwrap()
    }

    // An 8h workday 09:00-17:00 EST (14:00-22:00 UTC) on the given December day.
    fn december_day(day: u32) -> RawTimeEntry {
        entry(
            &format!("2026-12-{:02}T14:00:00.000", day),
            &format!("2026-12-{:02}T22:00:00.000", day),
            false,
        )
    }

    fn target(today: &str, start: &str, end: &str, entries: Vec<RawTimeEntry>) -> TargetResponse {
        compute_target(TargetInput {
            today: today.to_string(),
            start_date: start.to_string(),
            end_date: end.to_string(),
            entries,
        })
    }

    #[test]
    fn future_pto_is_scheduled_not_counted() {
        let mut entries: Vec<RawTimeEntry> = (1..=4).map(december_day).collect(); // Tue Dec 1 - Fri Dec 4
        entries.extend((21..=24).map(december_day)); // PTO Mon Dec 21 - Thu Dec 24
        let out = target("2026-12-04", "2026-12-01", "2026-12-31", entries);

        assert_eq!(out.progress.weekdays, 4);
        assert_eq!(out.progress.expected_hours, 32.0);
        assert_eq!(out.progress.billable_hours, 32.0);
        assert_eq!(out.progress.total_hours, 32.0);
        assert_eq!(out.progress.hours_diff, 0.0);
        assert_eq!(out.progress.scheduled_hours, 32.0);
        // Scheduled entries stay listed so the UI can show them as coming soon.
        assert_eq!(out.entries.len(), 8);
    }

    #[test]
    fn entry_late_today_in_new_york_still_counts() {
        // 20:00-22:00 EST on Dec 4 is already Dec 5 in UTC.
        let out = target("2026-12-04", "2026-12-01", "2026-12-31",
            vec![entry("2026-12-05T01:00:00.000", "2026-12-05T03:00:00.000", false)]);

        assert_eq!(out.progress.billable_hours, 2.0);
        assert_eq!(out.progress.scheduled_hours, 0.0);
    }

    #[test]
    fn future_nonbillable_entry_counts_nowhere_yet() {
        let out = target("2026-12-04", "2026-12-01", "2026-12-31",
            vec![entry("2026-12-21T14:00:00.000", "2026-12-21T15:00:00.000", true)]);

        assert_eq!(out.progress.total_hours, 0.0);
        assert_eq!(out.progress.billable_hours, 0.0);
        assert_eq!(out.progress.scheduled_hours, 0.0);
    }

    #[test]
    fn future_month_expects_nothing_yet() {
        let out = target("2026-12-04", "2027-01-01", "2027-01-31",
            vec![entry("2027-01-04T14:00:00.000", "2027-01-04T22:00:00.000", false)]);

        assert_eq!(out.progress.weekdays, 0);
        assert_eq!(out.progress.expected_hours, 0.0);
        assert_eq!(out.progress.billable_hours, 0.0);
        assert_eq!(out.progress.hours_diff, 0.0);
        assert_eq!(out.progress.scheduled_hours, 8.0);
    }

    #[test]
    fn past_month_counts_every_weekday_and_entry() {
        // November 2026 has 21 weekdays; viewed from December it is complete.
        let out = target("2026-12-04", "2026-11-01", "2026-11-30",
            vec![entry("2026-11-30T14:00:00.000", "2026-11-30T22:00:00.000", false)]);

        assert_eq!(out.progress.weekdays, 21);
        assert_eq!(out.progress.billable_hours, 8.0);
        assert_eq!(out.progress.scheduled_hours, 0.0);
    }
}
