#!/usr/bin/env ruby

require 'minitest/autorun'
require 'tmpdir'
require 'fileutils'
require 'open3'

# Issue #16: plain `make` is the everyday CLI month report, and it must
# re-export every time, even when an old this_month.csv is lying around.
class TestMakefile < Minitest::Test
  MAKEFILE = File.expand_path('../../Makefile', __dir__)

  # Run make against a copy of the Makefile in a scratch dir that already
  # holds a stale this_month.csv (the state that used to make `make this` a no-op).
  def make(*args)
    Dir.mktmpdir do |dir|
      FileUtils.cp(MAKEFILE, dir)
      FileUtils.touch(File.join(dir, 'this_month.csv'))
      output, _status = Open3.capture2e('make', '-C', dir, *args)
      output
    end
  end

  def test_plain_make_runs_the_month_report
    output = make('-n')

    assert_includes output, 'legacy/hack/this-month.sh'
    refute_includes output, 'gradlew'
  end

  def test_make_this_reexports_even_when_this_month_csv_exists
    output = make('-n', 'this')

    assert_includes output, 'legacy/hack/this-month.sh'
    refute_match(/Nothing to be done|is up to date/, output)
  end

  def test_make_help_lists_targets_by_group
    output = make('help')

    assert_match(/no target.*make this/i, output)
    %w[CLI Dashboard Android Tests].each do |group|
      assert_match(/^#{group}/, output, "help should have a #{group} section")
    end
    %w[this today weekly six run summary-json spin-watch build install
       test test-brain test-spin test-web test-android test-all clean help].each do |target|
      assert_match(/^\s+#{Regexp.escape(target)}\s/, output, "help should list `#{target}`")
    end
  end

  def test_make_all_still_builds_android
    output = make('-n', 'all')

    assert_includes output, 'gradlew assembleDebug'
  end

  # Issue #17: TDG's coverage step needs a real tool. `make coverage` measures
  # the Ruby CLI with simplecov and the Rust brain with cargo-llvm-cov.
  def test_make_coverage_measures_ruby_and_brain
    output = make('-n', 'coverage')

    assert_match(%r{COVERAGE=1 ruby legacy/test/run_tests\.rb}, output)
    assert_includes output, 'cargo llvm-cov'
  end

  def test_make_help_lists_coverage
    output = make('help')

    assert_match(/^\s+coverage\s/, output, 'help should list `coverage`')
  end

  # Issue #19: the gate before a tag (history asset current, versions agree).
  def test_make_release_check_runs_the_release_check
    output = make('-n', 'release-check')

    assert_includes output, 'ruby legacy/release_check.rb'
  end

  def test_make_help_lists_release_check
    output = make('help')

    assert_match(/^\s+release-check\s/, output, 'help should list `release-check`')
  end
end
