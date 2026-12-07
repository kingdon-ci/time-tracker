mod targets;
mod six_mixture;
mod moving_average;
mod raw_entry;

use targets::{TargetInput, compute_target};
use six_mixture::{SixMixtureInput, compute_six_mixture as run_six_mixture};
use moving_average::{HistoryInput, compute_history_summary as run_history_summary};

// 1MB buffers for input and output JSON communication
static mut INPUT_BUFFER: [u8; 1048576] = [0; 1048576];
static mut RESULT_BUFFER: [u8; 1048576] = [0; 1048576];

#[no_mangle]
pub extern "C" fn get_input_buffer_ptr() -> *mut u8 {
    (&raw mut INPUT_BUFFER).cast::<u8>()
}

#[no_mangle]
pub extern "C" fn get_result_buffer_ptr() -> *const u8 {
    (&raw const RESULT_BUFFER).cast::<u8>()
}

// Safely copy a string to the RESULT_BUFFER with null termination.
// The module is single-threaded and the host only reads the buffer after the call
// returns, so this is the only live reference to RESULT_BUFFER.
unsafe fn write_result_str(s: &str) -> *const u8 {
    let result_buffer = std::slice::from_raw_parts_mut((&raw mut RESULT_BUFFER).cast::<u8>(), 1048576);
    let bytes = s.as_bytes();
    if bytes.len() >= 1048575 {
        let err_msg = r#"{"error":"WASM output buffer overflow: Result size exceeds 1MB"}"#.as_bytes();
        result_buffer[..err_msg.len()].copy_from_slice(err_msg);
        result_buffer[err_msg.len()] = 0;
        return result_buffer.as_ptr();
    }
    let len = bytes.len();
    result_buffer[..len].copy_from_slice(&bytes[..len]);
    result_buffer[len] = 0; // Null terminator
    result_buffer.as_ptr()
}

#[no_mangle]
pub extern "C" fn compute_monthly_target(len: i32) -> *const u8 {
    if !(0..1048576).contains(&len) {
        return unsafe { write_result_str(r#"{"error":"Input size exceeds buffer limit of 1MB"}"#) };
    }
    let input_bytes = unsafe { std::slice::from_raw_parts((&raw const INPUT_BUFFER).cast::<u8>(), len as usize) };
    let input_str = match std::str::from_utf8(input_bytes) {
        Ok(s) => s,
        Err(_) => return unsafe { write_result_str(r#"{"error":"Invalid UTF-8 in input"}"#) },
    };

    let input: TargetInput = match serde_json::from_str(input_str) {
        Ok(val) => val,
        Err(e) => return unsafe { write_result_str(&format!(r#"{{"error":"Failed to parse input JSON: {}"}}"#, e)) },
    };

    let output = compute_target(input);
    let output_str = match serde_json::to_string(&output) {
        Ok(s) => s,
        Err(_) => return unsafe { write_result_str(r#"{"error":"Failed to serialize output"}"#) },
    };

    unsafe { write_result_str(&output_str) }
}

#[no_mangle]
pub extern "C" fn compute_six_mixture(len: i32) -> *const u8 {
    if !(0..1048576).contains(&len) {
        return unsafe { write_result_str(r#"{"error":"Input size exceeds buffer limit of 1MB"}"#) };
    }
    let input_bytes = unsafe { std::slice::from_raw_parts((&raw const INPUT_BUFFER).cast::<u8>(), len as usize) };
    let input_str = match std::str::from_utf8(input_bytes) {
        Ok(s) => s,
        Err(_) => return unsafe { write_result_str(r#"{"error":"Invalid UTF-8 in input"}"#) },
    };

    let input: SixMixtureInput = match serde_json::from_str(input_str) {
        Ok(val) => val,
        Err(e) => return unsafe { write_result_str(&format!(r#"{{"error":"Failed to parse input JSON: {}"}}"#, e)) },
    };

    let output = run_six_mixture(input);
    let output_str = match serde_json::to_string(&output) {
        Ok(s) => s,
        Err(_) => return unsafe { write_result_str(r#"{"error":"Failed to serialize output"}"#) },
    };

    unsafe { write_result_str(&output_str) }
}

#[no_mangle]
pub extern "C" fn compute_moving_average(len: i32) -> *const u8 {
    if !(0..1048576).contains(&len) {
        return unsafe { write_result_str(r#"{"error":"Input size exceeds buffer limit of 1MB"}"#) };
    }
    let input_bytes = unsafe { std::slice::from_raw_parts((&raw const INPUT_BUFFER).cast::<u8>(), len as usize) };
    let input_str = match std::str::from_utf8(input_bytes) {
        Ok(s) => s,
        Err(_) => return unsafe { write_result_str(r#"{"error":"Invalid UTF-8 in input"}"#) },
    };

    let input: HistoryInput = match serde_json::from_str(input_str) {
        Ok(val) => val,
        Err(e) => return unsafe { write_result_str(&format!(r#"{{"error":"Failed to parse input JSON: {}"}}"#, e)) },
    };

    let output = run_history_summary(input);
    let output_str = match serde_json::to_string(&output) {
        Ok(s) => s,
        Err(_) => return unsafe { write_result_str(r#"{"error":"Failed to serialize output"}"#) },
    };

    unsafe { write_result_str(&output_str) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raw_entry::RawTimeEntry;

    #[test]
    fn test_monthly_target_computation() {
        let entries_json = r#"[
            {"activity": {"name": "Work"}, "duration": {"startedAt": "2026-07-08T08:00:00Z", "stoppedAt": "2026-07-08T14:00:00Z"}, "note": {"text": "coding", "tags": []}},
            {"activity": {"name": "Break"}, "duration": {"startedAt": "2026-07-08T14:00:00Z", "stoppedAt": "2026-07-08T15:30:00Z"}, "note": {"text": "lunch", "tags": [{"label": "nonbillable"}]}},
            {"activity": {"name": "Work"}, "duration": {"startedAt": "2026-07-08T15:30:00Z", "stoppedAt": "2026-07-08T20:00:00Z"}, "note": {"text": "testing", "tags": []}}
        ]"#;
        let entries: Vec<RawTimeEntry> = serde_json::from_str(entries_json).unwrap();
        let input = TargetInput {
            today: "2026-07-08".to_string(),
            start_date: "2026-07-01".to_string(),
            end_date: "2026-07-31".to_string(),
            entries
        };

        let output = compute_target(input);

        assert_eq!(output.progress.total_hours, 12.0);
        assert_eq!(output.progress.billable_hours, 10.5);
        assert_eq!(output.progress.weekdays, 6); // Jul 1, 2, 3, 6, 7, 8 (6 weekdays)
        assert_eq!(output.progress.expected_hours, 48.0); // 6 * 8.0 = 48.0
        assert_eq!(output.progress.hours_diff, -37.5); // 10.5 - 48.0
        assert_eq!(output.entries.len(), 3);
        assert_eq!(output.entries[1].activity, "Break");
        assert!(output.entries[1].nonbillable);
    }

    #[test]
    fn test_six_mixture_computation() {
        let entries_json = r#"[
            {"activity": {"name": "Work"}, "duration": {"startedAt": "2026-07-07T08:00:00Z", "stoppedAt": "2026-07-07T13:00:00Z"}, "note": {"text": "coding", "tags": []}},
            {"activity": {"name": "Admin"}, "duration": {"startedAt": "2026-07-07T14:00:00Z", "stoppedAt": "2026-07-07T16:00:00Z"}, "note": {"text": "admin", "tags": [{"label": "nonbillable"}]}},
            {"activity": {"name": "Work"}, "duration": {"startedAt": "2026-07-06T08:00:00Z", "stoppedAt": "2026-07-06T16:00:00Z"}, "note": {"text": "testing", "tags": []}}
        ]"#;
        let entries: Vec<RawTimeEntry> = serde_json::from_str(entries_json).unwrap();
        let input = SixMixtureInput {
            today: "2026-07-08".to_string(),
            entries
        };

        let output = run_six_mixture(input);

        assert_eq!(output.entries.len(), 6);
        // Find July 7th
        let jul7 = output.entries.iter().find(|d| d.date == "2026-07-07").unwrap();
        assert_eq!(jul7.billable, 5.0);
        assert_eq!(jul7.nonbillable, 2.0);

        // Find July 6th
        let jul6 = output.entries.iter().find(|d| d.date == "2026-07-06").unwrap();
        assert_eq!(jul6.billable, 8.0);
        assert_eq!(jul6.nonbillable, 0.0);
    }

    #[test]
    fn test_six_mixture_includes_today() {
        // Regression test: "today" must be included in the 6-day window.
        // Previously the window was [yesterday-5, yesterday], silently dropping
        // any hours logged on the current day.
        let entries_json = r#"[
            {"activity": {"name": "Work"}, "duration": {"startedAt": "2026-07-08T08:00:00Z", "stoppedAt": "2026-07-08T12:00:00Z"}, "note": {"text": "today's work", "tags": []}}
        ]"#;
        let entries: Vec<RawTimeEntry> = serde_json::from_str(entries_json).unwrap();
        let input = SixMixtureInput {
            today: "2026-07-08".to_string(),
            entries
        };

        let output = run_six_mixture(input);

        assert_eq!(output.entries.len(), 6);
        let today_entry = output.entries.iter().find(|d| d.date == "2026-07-08")
            .expect("today's date must be present in the six-day window");
        assert_eq!(today_entry.billable, 4.0);
        assert_eq!(today_entry.nonbillable, 0.0);

        // Window should span July 3 through July 8 inclusive (6 days ending today)
        assert!(output.entries.iter().any(|d| d.date == "2026-07-03"));
        assert!(!output.entries.iter().any(|d| d.date == "2026-07-02"));
    }

    #[test]
    fn test_history_summary_rolling_comp() {
        let history = vec![
            moving_average::HistoryMonth {
                year: 2026,
                month: 1,
                total_hours: 172.22,
                expected_hours: 176.0,
                hours_diff: -3.78,
                percentage: 97.9,
                weekdays: 22,
                moving_avg_4m: None,
            },
            moving_average::HistoryMonth {
                year: 2026,
                month: 2,
                total_hours: 161.83,
                expected_hours: 160.0,
                hours_diff: 1.83,
                percentage: 101.1,
                weekdays: 20,
                moving_avg_4m: None,
            },
            moving_average::HistoryMonth {
                year: 2026,
                month: 3,
                total_hours: 168.04,
                expected_hours: 168.0,
                hours_diff: 0.04,
                percentage: 100.0,
                weekdays: 21,
                moving_avg_4m: None,
            },
            moving_average::HistoryMonth {
                year: 2026,
                month: 4,
                total_hours: 175.05,
                expected_hours: 176.0,
                hours_diff: -0.95,
                percentage: 99.5,
                weekdays: 22,
                moving_avg_4m: None,
            },
            moving_average::HistoryMonth {
                year: 2026,
                month: 5,
                total_hours: 168.84,
                expected_hours: 168.0,
                hours_diff: 0.84,
                percentage: 100.5,
                weekdays: 21,
                moving_avg_4m: None,
            },
            moving_average::HistoryMonth {
                year: 2026,
                month: 6,
                total_hours: 178.05,
                expected_hours: 176.0,
                hours_diff: 2.05,
                percentage: 101.2,
                weekdays: 22,
                moving_avg_4m: None,
            },
            moving_average::HistoryMonth {
                year: 2026,
                month: 7,
                total_hours: 182.19,
                expected_hours: 184.0,
                hours_diff: -1.81,
                percentage: 99.0,
                weekdays: 23,
                moving_avg_4m: None,
            },
        ];

        // Active month is August 2026 (month 8), with live diff of -4.0
        let input = HistoryInput {
            view_year: 2026,
            view_month: 8,
            current_month_diff: -4.0,
            history,
        };

        let output = run_history_summary(input);
        // Lookback covers preceding 5 months (months 3, 4, 5, 6, 7):
        // 0.04 + (-0.95) + 0.84 + 2.05 + (-1.81) = 0.17
        assert_eq!(output.historical_diff, 0.17);
        // Comp time balance = historical_diff + current_month_diff = 0.17 + (-4.0) = -3.83
        assert_eq!(output.comp_time_balance, -3.83);
        assert_eq!(output.lookback_count, 6);
    }
}
