"""Month-to-date progress for /api/data, kept free of spin_sdk so it can be unit tested."""
from datetime import timedelta


def count_weekdays(start, end):
    """Weekdays from start (inclusive) to end (exclusive)."""
    count = 0
    curr = start
    while curr < end:
        if curr.weekday() < 5:
            count += 1
        curr += timedelta(days=1)
    return count


def compute_progress(entries, today, start_date, end_date):
    """Progress for processed entries (each with duration_hours, nonbillable, date).

    Entries dated after `today` (e.g. PTO entered ahead of time) are scheduled,
    not worked: they count toward nothing yet, and their billable hours are
    reported as scheduled_hours. Expected hours never extend past today, so a
    month that has not started expects nothing.
    """
    today_str = today.isoformat()
    total_hours = 0.0
    scheduled_hours = 0.0
    for e in entries:
        if e.get("date") and e["date"] > today_str:
            if not e.get("nonbillable"):
                scheduled_hours += e["duration_hours"]
        else:
            total_hours += e["duration_hours"]

    last_counted_day = min(end_date, today)
    weekdays = count_weekdays(start_date, last_counted_day + timedelta(days=1))
    expected_hours = weekdays * 8.0

    return {
        "total_hours": total_hours,
        "expected_hours": expected_hours,
        "percentage": (total_hours / expected_hours * 100) if expected_hours > 0 else 0,
        "hours_diff": total_hours - expected_hours,
        "scheduled_hours": scheduled_hours,
        "status": "over" if total_hours >= expected_hours else "under",
        "weekdays": weekdays,
        "start_date": start_date.isoformat(),
        "end_date": end_date.isoformat(),
    }
