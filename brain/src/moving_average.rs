use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone)]
pub struct HistoryMonth {
    pub year: i32,
    pub month: i32,
    pub total_hours: f64,
    pub expected_hours: f64,
    pub hours_diff: f64,
    pub percentage: f64,
    pub weekdays: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moving_avg_4m: Option<f64>,
}

#[derive(Deserialize)]
pub struct HistoryInput {
    pub view_year: i32,
    pub view_month: i32,
    pub current_month_diff: f64,
    pub history: Vec<HistoryMonth>,
}

#[derive(Serialize)]
pub struct HistoryOutput {
    pub comp_time_balance: f64,
    pub lookback_count: i32,
    pub historical_diff: f64,
    /// "YYYY-MM" for each of the five calendar months before the view month
    /// that history should cover (it starts earlier) but has no record for.
    /// Not empty means the history is stale and the balance is incomplete.
    pub missing_months: Vec<String>,
    pub months: Vec<HistoryMonth>,
}

/// Months since year 0, so calendar months can be compared and stepped through.
fn month_ordinal(year: i32, month: i32) -> i32 {
    year * 12 + (month - 1)
}

pub fn compute_history_summary(input: HistoryInput) -> HistoryOutput {
    let mut all_months = input.history.clone();
    
    // Sort months chronologically
    all_months.sort_by(|a, b| {
        if a.year != b.year {
            a.year.cmp(&b.year)
        } else {
            a.month.cmp(&b.month)
        }
    });

    // Find the index of the view month
    let mut view_idx = None;
    for (idx, m) in all_months.iter().enumerate() {
        if m.year == input.view_year && m.month == input.view_month {
            view_idx = Some(idx);
            break;
        }
    }

    // The view month always uses the live diff. If it is not on file, insert a temporary one
    let target_diff = input.current_month_diff;
    match view_idx {
        Some(idx) => {
            all_months[idx].hours_diff = input.current_month_diff;
        },
        None => {
            let temp_month = HistoryMonth {
                year: input.view_year,
                month: input.view_month,
                total_hours: 0.0,
                expected_hours: 0.0,
                hours_diff: input.current_month_diff,
                percentage: 0.0,
                weekdays: 0,
                moving_avg_4m: None,
            };
            all_months.push(temp_month);
            all_months.sort_by(|a, b| {
                if a.year != b.year {
                    a.year.cmp(&b.year)
                } else {
                    a.month.cmp(&b.month)
                }
            });
        }
    };

    // Calculate 4-month moving average for all months
    let n = all_months.len();
    for i in 0..n {
        if i >= 3 {
            let sum: f64 = all_months[i-3..=i].iter().map(|m| m.hours_diff).sum();
            let avg = sum / 4.0;
            all_months[i].moving_avg_4m = Some((avg * 100.0).round() / 100.0);
        } else {
            all_months[i].moving_avg_4m = None;
        }
    }

    // Calculate Rolling Comp: the five calendar months before the view month,
    // plus the view month's diff. A month that is not on file is never replaced
    // by an older one: it is reported as missing instead, unless it predates
    // the start of history.
    let mut historical_diff = 0.0;
    let mut lookback_count = 1;
    let mut missing_months = Vec::new();

    let view_ordinal = month_ordinal(input.view_year, input.view_month);
    let first_ordinal = input.history.iter().map(|m| month_ordinal(m.year, m.month)).min();
    for ordinal in (view_ordinal - 5)..view_ordinal {
        match all_months.iter().find(|m| month_ordinal(m.year, m.month) == ordinal) {
            Some(month) => {
                historical_diff += month.hours_diff;
                lookback_count += 1;
            }
            None => {
                if first_ordinal.is_some_and(|first| ordinal > first) {
                    missing_months.push(format!("{:04}-{:02}", ordinal.div_euclid(12), ordinal.rem_euclid(12) + 1));
                }
            }
        }
    }

    let comp_time_balance = historical_diff + target_diff;

    HistoryOutput {
        comp_time_balance: (comp_time_balance * 100.0).round() / 100.0,
        lookback_count,
        historical_diff: (historical_diff * 100.0).round() / 100.0,
        missing_months,
        months: all_months,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Issue #19: the rolling comp is the five calendar months before the view
    // month plus the live month. When history is stale, older months must not
    // slide into the window, and the gap has to be reported.

    fn month(year: i32, month: i32, hours_diff: f64) -> HistoryMonth {
        HistoryMonth {
            year,
            month,
            total_hours: 160.0 + hours_diff,
            expected_hours: 160.0,
            hours_diff,
            percentage: 100.0,
            weekdays: 20,
            moving_avg_4m: None,
        }
    }

    fn summary(view_year: i32, view_month: i32, live_diff: f64, history: Vec<HistoryMonth>) -> HistoryOutput {
        compute_history_summary(HistoryInput {
            view_year,
            view_month,
            current_month_diff: live_diff,
            history,
        })
    }

    #[test]
    fn contiguous_history_sums_the_five_preceding_months() {
        // Jun-Nov 2026 on file, viewing December: the window is Jul-Nov.
        let history = vec![
            month(2026, 6, 100.0), // outside the window
            month(2026, 7, 1.0),
            month(2026, 8, 2.0),
            month(2026, 9, 3.0),
            month(2026, 10, 4.0),
            month(2026, 11, 5.0),
        ];
        let out = summary(2026, 12, -0.5, history);

        assert_eq!(out.historical_diff, 15.0);
        assert_eq!(out.comp_time_balance, 14.5);
        assert_eq!(out.lookback_count, 6);
        assert!(out.missing_months.is_empty());
    }

    #[test]
    fn stale_history_does_not_borrow_older_months() {
        // History stops at September, viewing December: October and November
        // are missing, and May/June must not take their place.
        let history = vec![
            month(2026, 5, 100.0),
            month(2026, 6, 100.0),
            month(2026, 7, 1.0),
            month(2026, 8, 2.0),
            month(2026, 9, 3.0),
        ];
        let out = summary(2026, 12, -0.5, history);

        assert_eq!(out.historical_diff, 6.0);
        assert_eq!(out.comp_time_balance, 5.5);
        assert_eq!(out.lookback_count, 4);
        assert_eq!(out.missing_months, vec!["2026-10", "2026-11"]);
    }

    #[test]
    fn months_before_history_began_are_not_missing() {
        // Tracking started in November 2024: Aug-Oct 2024 were never expected.
        let history = vec![month(2024, 11, 1.0), month(2024, 12, 2.0)];
        let out = summary(2025, 1, 0.0, history);

        assert_eq!(out.historical_diff, 3.0);
        assert_eq!(out.lookback_count, 3);
        assert!(out.missing_months.is_empty());
    }

    #[test]
    fn empty_history_reports_nothing_missing() {
        let out = summary(2026, 12, -0.5, vec![]);

        assert_eq!(out.historical_diff, 0.0);
        assert_eq!(out.comp_time_balance, -0.5);
        assert_eq!(out.lookback_count, 1);
        assert!(out.missing_months.is_empty());
    }

    #[test]
    fn window_and_gaps_cross_a_year_boundary() {
        // Viewing February 2027: the window is Sep 2026 - Jan 2027.
        let history = vec![
            month(2026, 8, 100.0), // outside the window
            month(2026, 9, 1.0),
            month(2026, 10, 2.0),
            month(2026, 12, 4.0),
        ];
        let out = summary(2027, 2, 0.0, history);

        assert_eq!(out.historical_diff, 7.0);
        assert_eq!(out.lookback_count, 4);
        assert_eq!(out.missing_months, vec!["2026-11", "2027-01"]);
    }

    #[test]
    fn view_month_on_file_still_uses_the_live_diff() {
        // Paging back to a month that is already archived keeps using the
        // live figure for that month (v0.6.1 behaviour).
        let history = vec![
            month(2026, 9, 1.0),
            month(2026, 10, 2.0),
            month(2026, 11, -9.0),
        ];
        let out = summary(2026, 11, -1.0, history);

        assert_eq!(out.historical_diff, 3.0);
        assert_eq!(out.comp_time_balance, 2.0);
        assert_eq!(out.lookback_count, 3);
        assert!(out.missing_months.is_empty());
    }
}
