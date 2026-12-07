#!/usr/bin/env ruby

require 'minitest/autorun'
require 'tmpdir'
require 'fileutils'
require 'json'
require 'date'
require 'open3'
require_relative '../release_check'

# Issue #19: `make release-check` is the gate before a tag. The Android app
# reads history only from its bundled asset, and twice a release was prepared
# with that asset months behind. This makes the forgotten step loud.
class TestReleaseCheck < Minitest::Test
  ASSET = 'android/app/src/main/assets/history_summary.json'
  TODAY = Date.new(2026, 12, 6)

  def months(from, to)
    list = []
    current = Date.new(from[0], from[1], 1)
    last = Date.new(to[0], to[1], 1)
    while current <= last
      list << { 'year' => current.year, 'month' => current.month, 'hours_diff' => 0.0 }
      current = current.next_month
    end
    list
  end

  # A scratch project tree that is ready to tag as v0.7.0 unless told otherwise.
  def tree(asset_months: months([2024, 11], [2026, 11]), gradle: '0.7.0', root_pkg: '0.7.0', web_pkg: '0.7.0',
           changelog: "# Changelog\n\n## v0.7.0 - Scheduled Time (2026-12-07)\n\n## v0.6.2 - Older (2026-09-01)\n")
    Dir.mktmpdir do |dir|
      FileUtils.mkdir_p(File.join(dir, File.dirname(ASSET)))
      FileUtils.mkdir_p(File.join(dir, 'web'))
      unless asset_months.nil?
        File.write(File.join(dir, ASSET), JSON.pretty_generate('months' => asset_months))
      end
      File.write(File.join(dir, 'android/app/build.gradle.kts'),
                 "android {\n    defaultConfig {\n        versionCode = 4\n        versionName = \"#{gradle}\"\n    }\n}\n")
      File.write(File.join(dir, 'package.json'), JSON.generate('name' => 'root', 'version' => root_pkg))
      File.write(File.join(dir, 'web/package.json'), JSON.generate('name' => 'web', 'version' => web_pkg))
      File.write(File.join(dir, 'CHANGELOG.md'), changelog)
      yield dir
    end
  end

  def problems(today: TODAY, **options)
    tree(**options) { |dir| ReleaseCheck.new(dir, today: today).problems }
  end

  def git(dir, *args)
    _out, status = Open3.capture2e('git', '-C', dir, '-c', 'user.name=test', '-c', 'user.email=test@example.com',
                                   '-c', 'commit.gpgsign=false', *args)
    assert status.success?, "git #{args.join(' ')} failed"
  end

  # Happy path: history through last month, one version everywhere, dated changelog.
  def test_ready_tree_has_no_problems
    assert_empty problems
  end

  # Negative: the asset stops at September while November has closed.
  def test_stale_history_asset_names_the_missing_months
    found = problems(asset_months: months([2024, 11], [2026, 9]))

    assert_equal 1, found.length
    assert_match(/2026-10, 2026-11/, found.first)
    assert_match(/ends at 2026-09/, found.first)
    assert_match(/make summary-json/, found.first)
  end

  # Negative: on the first of the month, the month that just closed is already due.
  def test_month_that_closed_yesterday_is_already_expected
    found = problems(today: Date.new(2027, 1, 1))

    assert_equal 1, found.length
    assert_match(/2026-12/, found.first)
  end

  # Negative: months before tracking began are not expected.
  def test_young_history_only_needs_the_months_since_it_began
    assert_empty problems(asset_months: months([2026, 10], [2026, 11]))
  end

  # Negative: no asset at all.
  def test_missing_history_asset_is_a_problem
    found = problems(asset_months: nil)

    assert_equal 1, found.length
    assert_match(/history_summary\.json/, found.first)
  end

  # Negative: a regenerated asset that was never committed would not be in the tag.
  def test_uncommitted_history_asset_is_a_problem
    tree do |dir|
      git(dir, 'init', '-q')
      git(dir, 'add', '.')
      git(dir, 'commit', '-q', '-m', 'init')
      assert_empty ReleaseCheck.new(dir, today: TODAY).problems

      File.write(File.join(dir, ASSET), JSON.pretty_generate('months' => months([2024, 12], [2026, 11])))
      found = ReleaseCheck.new(dir, today: TODAY).problems

      assert_equal 1, found.length
      assert_match(/uncommitted/, found.first)
    end
  end

  # Negative: one of the version strings was not bumped.
  def test_version_strings_must_agree
    found = problems(web_pkg: '0.6.2')

    assert_equal 1, found.length
    assert_match(/disagree/, found.first)
    assert_match(/web\/package\.json 0\.6\.2/, found.first)
  end

  # Negative: every version string still says the last release.
  def test_changelog_must_match_the_version_strings
    found = problems(gradle: '0.6.2', root_pkg: '0.6.2', web_pkg: '0.6.2')

    assert_equal 1, found.length
    assert_match(/CHANGELOG\.md starts at v0\.7\.0/, found.first)
    assert_match(/0\.6\.2/, found.first)
  end

  # Negative: the changelog entry has not been given its release date.
  def test_unreleased_changelog_entry_is_a_problem
    found = problems(changelog: "# Changelog\n\n## v0.7.0 - Scheduled Time (Unreleased)\n")

    assert_equal 1, found.length
    assert_match(/Unreleased/, found.first)
  end
end
