#!/usr/bin/env ruby

require 'minitest/autorun'
require 'date'
require_relative '../export'

# Issue #15: PTO and holidays are entered ahead of time. Entries dated after
# today (America/New_York) must not count toward worked hours.
class TestScheduledHours < Minitest::Test
  def setup
    @exporter = EarlyExporter.new(
      test_mode: true,
      api_key: 'test_key',
      api_secret: 'test_secret',
      include_nonbillable: false,
      only_nonbillable: false
    )
  end

  # Early returns UTC timestamps without a zone designator.
  def entry(started_at_utc, stopped_at_utc)
    {
      'activity' => { 'name' => 'Work' },
      'duration' => { 'startedAt' => started_at_utc, 'stoppedAt' => stopped_at_utc },
      'note' => { 'text' => '', 'tags' => [] }
    }
  end

  # An 8h workday 09:00-17:00 EST (14:00-22:00 UTC) on the given December day.
  def december_day(day)
    entry(format('2026-12-%02dT14:00:00.000', day), format('2026-12-%02dT22:00:00.000', day))
  end

  def progress_for(entries, start_date, end_date, today)
    Date.stub :today, today do
      @exporter.send(:calculate_progress, entries, start_date, end_date)
    end
  end

  # Happy path: four worked days plus four days of PTO later in the month.
  def test_future_pto_is_scheduled_not_counted
    worked = (1..4).map { |d| december_day(d) }   # Tue Dec 1 - Fri Dec 4
    pto = (21..24).map { |d| december_day(d) }    # Mon Dec 21 - Thu Dec 24
    progress = progress_for(worked + pto, Date.new(2026, 12, 1), Date.new(2026, 12, 31), Date.new(2026, 12, 4))

    assert_equal 4, progress[:weekdays]
    assert_in_delta 32.0, progress[:expected_hours], 0.001
    assert_in_delta 32.0, progress[:total_hours], 0.001
    assert_in_delta 0.0, progress[:hours_diff], 0.001
    assert_in_delta 32.0, progress[:scheduled_hours], 0.001
    assert_equal :over, progress[:status]
  end

  # Negative: an evening entry today is already tomorrow in UTC, but still counts.
  def test_entry_late_today_in_new_york_still_counts
    evening = entry('2026-12-05T01:00:00.000', '2026-12-05T03:00:00.000') # 20:00-22:00 EST Dec 4
    progress = progress_for([evening], Date.new(2026, 12, 1), Date.new(2026, 12, 31), Date.new(2026, 12, 4))

    assert_in_delta 2.0, progress[:total_hours], 0.001
    assert_in_delta 0.0, progress[:scheduled_hours], 0.001
  end

  # Negative: just after midnight tomorrow (New York) is scheduled, not worked.
  def test_entry_just_after_midnight_tomorrow_is_scheduled
    early = entry('2026-12-05T05:30:00.000', '2026-12-05T06:30:00.000') # 00:30-01:30 EST Dec 5
    progress = progress_for([early], Date.new(2026, 12, 1), Date.new(2026, 12, 31), Date.new(2026, 12, 4))

    assert_in_delta 0.0, progress[:total_hours], 0.001
    assert_in_delta 1.0, progress[:scheduled_hours], 0.001
  end

  # Negative: a month that has not started expects nothing and counts nothing.
  def test_future_month_expects_nothing_yet
    pto = entry('2027-01-04T14:00:00.000', '2027-01-04T22:00:00.000')
    progress = progress_for([pto], Date.new(2027, 1, 1), Date.new(2027, 1, 31), Date.new(2026, 12, 4))

    assert_equal 0, progress[:weekdays]
    assert_in_delta 0.0, progress[:expected_hours], 0.001
    assert_in_delta 0.0, progress[:total_hours], 0.001
    assert_in_delta 8.0, progress[:scheduled_hours], 0.001
  end

  # Negative: completed months are untouched, including the legacy pre-April-2026
  # discount (March 2026 has 22 weekdays but expects 21).
  def test_past_month_keeps_legacy_discount
    worked = entry('2026-03-02T14:00:00.000', '2026-03-02T22:00:00.000')
    progress = progress_for([worked], Date.new(2026, 3, 1), Date.new(2026, 3, 31), Date.new(2026, 12, 4))

    assert_equal 21, progress[:weekdays]
    assert_in_delta 168.0, progress[:expected_hours], 0.001
    assert_in_delta 8.0, progress[:total_hours], 0.001
    assert_in_delta 0.0, progress[:scheduled_hours], 0.001
  end

  # Happy path: `make this` tells you what is on the calendar but not counted.
  def test_cli_output_reports_scheduled_hours
    pto = (21..24).map { |d| december_day(d) }
    progress = progress_for([december_day(1)] + pto, Date.new(2026, 12, 1), Date.new(2026, 12, 31), Date.new(2026, 12, 4))
    lines = @exporter.send(:format_progress_output, progress).lines.map(&:chomp)

    assert_equal 2, lines.length
    assert_match(/\AProgress: 25\.0% \(24\.0 hours under target\)/, lines[0])
    assert_equal 'Scheduled ahead (not counted yet): 32.0 hours', lines[1]
  end

  # Negative: with nothing scheduled the output stays a single Progress line.
  def test_cli_output_without_scheduled_hours_is_one_line
    progress = progress_for([december_day(1)], Date.new(2026, 12, 1), Date.new(2026, 12, 31), Date.new(2026, 12, 4))
    output = @exporter.send(:format_progress_output, progress)

    assert_equal 1, output.lines.length
    refute_match(/Scheduled/, output)
  end

  # The dashboard JSON needs each entry's New York date to tell worked from scheduled.
  def test_json_entries_carry_new_york_date
    require 'tempfile'
    require 'json'
    evening = entry('2026-12-05T01:00:00.000', '2026-12-05T03:00:00.000') # 20:00 EST Dec 4
    pto = december_day(21)
    Tempfile.create(['data', '.json']) do |file|
      exporter = EarlyExporter.new(test_mode: true, output_file: file.path, include_nonbillable: true)
      Date.stub :today, Date.new(2026, 12, 4) do
        exporter.send(:write_json, [evening, pto], Date.new(2026, 12, 1), Date.new(2026, 12, 31))
      end
      data = JSON.parse(File.read(file.path))

      assert_equal %w[2026-12-04 2026-12-21], data['entries'].map { |e| e['date'] }
      assert_in_delta 8.0, data['progress']['scheduled_hours'], 0.001
    end
  end
end
