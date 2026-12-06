#!/usr/bin/env ruby

# Simple test runner that executes all test files

# `make coverage` sets COVERAGE=1. SimpleCov has to start before any code
# under test is loaded. simplecov 0.22 is the last line that runs on Ruby 2.6.
if ENV['COVERAGE']
  begin
    require 'simplecov'
  rescue LoadError
    abort "COVERAGE=1 needs simplecov: gem install --user-install simplecov -v '~> 0.22' (or bundle install)"
  end
  SimpleCov.start do
    root File.expand_path('../..', __dir__)
    coverage_dir 'coverage/ruby'
    add_filter '/legacy/test/'
    add_filter '/node_modules/'
    enable_coverage :branch
  end
end

require 'minitest/autorun'

# Add the project root to the load path
$LOAD_PATH.unshift(File.expand_path('..', __dir__))

# Require all test files
test_files = Dir[File.join(__dir__, 'test_*.rb')]
test_files.each { |file| require file }

puts "\n=== Running EARLY Export Tool Tests ==="
puts "Found #{test_files.length} test files:"
test_files.each { |file| puts "  - #{File.basename(file)}" }
puts ""