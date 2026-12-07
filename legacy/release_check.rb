#!/usr/bin/env ruby

require 'json'
require 'date'
require 'open3'

# `make release-check`: what has to be true before a release is tagged.
#
# The Android app reads history only from its bundled history_summary.json, so
# an APK built from a stale asset shows a wrong rolling comp balance. Running
# `make summary-json` at month close is easy to forget (#14, #18); this check
# makes forgetting it loud. It also catches a half-finished version bump.
class ReleaseCheck
  ASSET = 'android/app/src/main/assets/history_summary.json'
  GRADLE = 'android/app/build.gradle.kts'
  PACKAGES = ['package.json', 'web/package.json'].freeze
  CHANGELOG = 'CHANGELOG.md'
  # The rolling comp looks back this many months before the current one.
  LOOKBACK_MONTHS = 5

  def initialize(root = File.expand_path('..', __dir__), today: Date.today)
    @root = root
    @today = today
  end

  # Problems to fix before tagging, one sentence each. Empty means ready.
  def problems
    history_problems + version_problems
  end

  private

  def path(relative)
    File.join(@root, relative)
  end

  def history_problems
    months = asset_months
    if months.nil? || months.empty?
      return ["#{ASSET} is missing or unreadable. Run `make summary-json` and commit it."]
    end

    # Every closed month the rolling comp will look at, back to where history began.
    this_month = Date.new(@today.year, @today.month, 1)
    expected = (1..LOOKBACK_MONTHS).map { |back| this_month << back }.select { |month| month > months.min }
    missing = (expected - months).sort

    found = []
    unless missing.empty?
      found << "#{ASSET} is missing #{missing.map { |month| month.strftime('%Y-%m') }.join(', ')} " \
               "(it ends at #{months.max.strftime('%Y-%m')}). Run `make summary-json` and commit it."
    end
    if uncommitted?(ASSET)
      found << "#{ASSET} has uncommitted changes, so a tag would not include them. Commit it first."
    end
    found
  end

  # The first day of each month on file, or nil when the asset cannot be read.
  def asset_months
    data = JSON.parse(File.read(path(ASSET), encoding: 'UTF-8'))
    data.fetch('months').map { |month| Date.new(month.fetch('year'), month.fetch('month'), 1) }
  rescue SystemCallError, JSON::ParserError, KeyError, TypeError, ArgumentError, NoMethodError
    nil
  end

  # True when git sees a difference between the file and the last commit.
  # Outside a git checkout there is nothing to compare, so the answer is no.
  def uncommitted?(relative)
    output, status = Open3.capture2e('git', '-C', @root, 'status', '--porcelain', '--', relative)
    status.success? && !output.strip.empty?
  rescue SystemCallError
    false
  end

  def version_problems
    versions = { 'android versionName' => gradle_version }
    PACKAGES.each { |package| versions[package] = package_version(package) }

    if versions.values.any?(&:nil?) || versions.values.uniq.length > 1
      listing = versions.map { |name, version| "#{name} #{version || 'not found'}" }.join(', ')
      return ["Version strings disagree: #{listing}."]
    end

    version = versions.values.first
    heading = changelog_heading
    return ["#{CHANGELOG} has no release heading."] if heading.nil?

    found = []
    top = heading[/v?(\d+\.\d+\.\d+)/, 1]
    if top != version
      found << "#{CHANGELOG} starts at v#{top}, but the version strings say #{version}. " \
               "Bump #{GRADLE} (versionName and versionCode) and #{PACKAGES.join(', ')}."
    end
    if heading =~ /unreleased/i
      found << "#{CHANGELOG} still marks v#{top} as Unreleased. Give it its release date."
    end
    found
  end

  def gradle_version
    File.read(path(GRADLE), encoding: 'UTF-8')[/versionName\s*=\s*"([^"]+)"/, 1]
  rescue SystemCallError
    nil
  end

  def package_version(relative)
    JSON.parse(File.read(path(relative), encoding: 'UTF-8'))['version']
  rescue SystemCallError, JSON::ParserError
    nil
  end

  # The newest entry: the first "## ..." line.
  def changelog_heading
    File.foreach(path(CHANGELOG), encoding: 'UTF-8').find { |line| line.start_with?('## ') }
  rescue SystemCallError
    nil
  end
end

if __FILE__ == $0
  problems = ReleaseCheck.new.problems
  if problems.empty?
    puts 'Release check passed: the history asset is current and committed, and the version strings agree.'
  else
    puts 'Release check failed:'
    problems.each { |problem| puts "  - #{problem}" }
    exit 1
  end
end
