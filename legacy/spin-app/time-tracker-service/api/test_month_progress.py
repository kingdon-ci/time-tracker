"""Issue #15: entries dated after today (America/New_York) are scheduled, not worked.

Run with: python3 -m unittest discover -s legacy/spin-app/time-tracker-service/api
"""
import unittest
from datetime import date

from month_progress import compute_progress


def entry(day, hours=8.0, nonbillable=False):
    """A processed /api/data entry; `day` is its America/New_York date string."""
    return {"duration_hours": hours, "nonbillable": nonbillable, "date": day}


DEC_START, DEC_END = date(2026, 12, 1), date(2026, 12, 31)
FRI_DEC_4 = date(2026, 12, 4)


class ComputeProgressTest(unittest.TestCase):
    def test_future_pto_is_scheduled_not_counted(self):
        worked = [entry(f"2026-12-0{d}") for d in range(1, 5)]   # Tue Dec 1 - Fri Dec 4
        pto = [entry(f"2026-12-{d}") for d in range(21, 25)]     # Mon Dec 21 - Thu Dec 24
        progress = compute_progress(worked + pto, FRI_DEC_4, DEC_START, DEC_END)

        self.assertEqual(progress["weekdays"], 4)
        self.assertEqual(progress["expected_hours"], 32.0)
        self.assertEqual(progress["total_hours"], 32.0)
        self.assertEqual(progress["hours_diff"], 0.0)
        self.assertEqual(progress["scheduled_hours"], 32.0)
        self.assertEqual(progress["status"], "over")
        self.assertEqual(progress["start_date"], "2026-12-01")
        self.assertEqual(progress["end_date"], "2026-12-31")

    def test_entry_dated_today_counts(self):
        progress = compute_progress([entry("2026-12-04", 2.0)], FRI_DEC_4, DEC_START, DEC_END)

        self.assertEqual(progress["total_hours"], 2.0)
        self.assertEqual(progress["scheduled_hours"], 0.0)

    def test_entry_without_a_date_counts(self):
        progress = compute_progress([entry("", 1.5)], FRI_DEC_4, DEC_START, DEC_END)

        self.assertEqual(progress["total_hours"], 1.5)
        self.assertEqual(progress["scheduled_hours"], 0.0)

    def test_future_nonbillable_entry_is_not_scheduled_billable_time(self):
        progress = compute_progress([entry("2026-12-21", 1.0, nonbillable=True)], FRI_DEC_4, DEC_START, DEC_END)

        self.assertEqual(progress["total_hours"], 0.0)
        self.assertEqual(progress["scheduled_hours"], 0.0)

    def test_future_month_expects_nothing_yet(self):
        progress = compute_progress([entry("2027-01-04")], FRI_DEC_4, date(2027, 1, 1), date(2027, 1, 31))

        self.assertEqual(progress["weekdays"], 0)
        self.assertEqual(progress["expected_hours"], 0.0)
        self.assertEqual(progress["percentage"], 0)
        self.assertEqual(progress["scheduled_hours"], 8.0)


if __name__ == "__main__":
    unittest.main()
