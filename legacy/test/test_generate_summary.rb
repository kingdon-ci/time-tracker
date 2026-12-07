#!/usr/bin/env ruby

require 'minitest/autorun'
require 'tmpdir'
require 'date'
require_relative '../generate_summary'

# Issue #19: the month-close step (`make summary-json`) has to work wherever it
# runs. With no LANG set (cron, launchd, CI) Ruby reads files as US-ASCII, and
# one accented character in a note used to abort the whole summary.
class TestGenerateSummary < Minitest::Test
  # Run the block as if the process had started without a UTF-8 locale.
  def with_ascii_locale
    original = Encoding.default_external
    verbose = $VERBOSE
    $VERBOSE = nil
    Encoding.default_external = Encoding::US_ASCII
    yield
  ensure
    Encoding.default_external = original
    $VERBOSE = verbose
  end

  def summarize(rows, year, month, today: Date.new(2026, 12, 6))
    Dir.mktmpdir do |dir|
      file = File.join(dir, format('%04d_%02d_history.csv', year, month))
      File.write(file, "Activity,Duration,Note\n" + rows.join("\n") + "\n", encoding: 'UTF-8')
      Date.stub :today, today do
        SummaryGenerator.new(dir).send(:process_file, file, year, month)
      end
    end
  end

  # Happy path: a note with accents and an emoji is read under an ASCII locale.
  def test_reads_non_ascii_notes_without_a_utf8_locale
    rows = ['Email,01:30:00,Café review — naïve résumé ☕', 'Development,02:00:00,Plain note']
    summary = with_ascii_locale { summarize(rows, 2026, 11) }

    assert_in_delta 3.5, summary[:total_hours], 0.001
    assert_equal 21, summary[:weekdays] # November 2026
    assert_in_delta 168.0, summary[:expected_hours], 0.001
  end

  # Negative: plain ASCII history gives the same answer under either locale.
  def test_ascii_history_is_the_same_under_either_locale
    rows = ['Email,01:30:00,Morning triage', 'Development,02:00:00,Plain note']

    assert_equal summarize(rows, 2026, 11), with_ascii_locale { summarize(rows, 2026, 11) }
  end

  # Negative: an archived month with no entries is 0 hours, not an error.
  def test_empty_month_counts_no_hours
    summary = with_ascii_locale { summarize([], 2026, 11) }

    assert_in_delta 0.0, summary[:total_hours], 0.001
    assert_in_delta(-168.0, summary[:hours_diff], 0.001)
  end

  # Negative: the legacy pre-April-2026 discount is untouched (March 2026 has
  # 22 weekdays but expects 21).
  def test_legacy_discount_is_preserved
    summary = summarize(['Email,08:00:00,Café'], 2026, 3)

    assert_equal 21, summary[:weekdays]
    assert_in_delta 168.0, summary[:expected_hours], 0.001
  end
end
