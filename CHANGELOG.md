# Changelog

## v0.7.0 - Scheduled Time & Plain `make` (2026-12-06)

### New Features

**Scheduled time: "Coming soon!" (#15):**
- PTO and holidays entered ahead of time are now *scheduled*, not worked. Entries dated after today (America/New_York) no longer count toward pacing, the rolling comp balance, or the monthly trend. Four days of December PTO used to read as "31.4 hours over target" on Dec 6; the month now reads 0.6 hours under, with 32 hours scheduled.
- New `scheduled_hours` in the WASM brain (`compute_monthly_target`), the Spin `/api/data` progress, and the Ruby CLI/JSON exports.
- `make this` prints `Scheduled ahead (not counted yet): N hours` when anything is scheduled.
- The web Activity Stream and the Android entry list show scheduled entries dimmed with a "Coming soon!" tag.
- A month that has not started yet expects nothing (0 expected, 0 counted) instead of showing a full month's deficit.

**Plain `make` is the month report again (#16):**
- `make` with no target runs `make this`; `make all` still builds Android.
- `make this` always re-exports: an existing `this_month.csv` no longer turns it into a no-op, so `make clean` is no longer needed first.
- New `make help`, plus `test-spin`, `test-web` and `test-all` targets.

**Stale history is called out, not papered over (#19):**
- The rolling comp balance now sums the five *calendar* months before the view month. When `history_summary.json` is missing recent months, older months no longer slide into the window to make up the count. The Android Rolling Comp card and the web gauge show `History missing: Oct 2026, Nov 2026` instead.
- New `missing_months` in the WASM brain's `compute_moving_average` output. With complete history it is empty and every balance is unchanged.
- New `make release-check`, the gate before a tag: it fails when the Android history asset does not run through the last closed month or has uncommitted changes, or when the version strings and the CHANGELOG disagree.
- `make summary-json` reads history as UTF-8 under any locale. It used to abort on the first accented note when no `LANG` was set (cron, launchd, CI).

**Historical Data Synchronization:**
- Synchronized the Android `history_summary.json` asset with finalized October 2026 (`+2.34h`) and November 2026 (`+9.57h`). The asset had stopped at September; the five-month lookback (Jul–Nov) now reads `+6.35h`.

### Dependencies & Tooling
- The Spin Python component builds from a uv-managed venv (`make spin-deps`) with `componentize-py` 0.25.1 and `spin-sdk` 4.0.0 pinned, replacing the Homebrew `componentize-py`.
- Web tests run on Node's built-in test runner (`npm test`), with no new dependencies.
- The Spin API's progress math moved to `month_progress.py` so it can be unit tested without `spin_sdk`.
- Ruby dashboard JSON entries now carry their America/New_York `date`.
- CI now also runs the web tests and build, the Spin API tests, and `cargo clippy -D warnings` (#19).

**Dependency update pass (#17):**
- Rust brain: `brain/Cargo.lock` is now committed for reproducible `brain.wasm` builds. serde 1.0.229, serde_json 1.0.156, chrono 0.4.45. `make lint` (clippy `-D warnings`) passes again on Rust 1.95: no references to `static mut` buffers, plus range-contains, `saturating_sub` and slice-iteration cleanups. No behavior change.
- Android toolchain: Gradle 9.5.0 → 9.9.3, AGP 9.1.0 → 9.5.3, Kotlin 2.2.10 → 2.5.0, compileSdk 35 → 37.1 (targetSdk stays 35), JVM target 1.8 → 11. `kotlinOptions` is replaced by `kotlin { compilerOptions }`.
- Android libraries: Compose BOM 2024.06.00 → 2026.12.00 (Compose 1.13.1, Material3 1.5.0, plus explicit `material-icons-core`), OkHttp 4.12.0 → 5.5.1, core-ktx 1.12.0 → 1.19.1, activity-compose 1.8.2 → 1.13.0, lifecycle 2.7.0 → 2.11.1, security-crypto 1.1.0-alpha06 → 1.1.0, kotlinx-serialization-json 1.6.3 → 1.13.0, org.json 20240303 → 20260814, androidx.test.ext:junit 1.1.5 → 1.3.0, espresso 3.5.1 → 3.7.0. Chicory 1.7.5 and junit 4.13.2 are already the latest.
- Web (within semver): react/react-dom 19.3.1, vite 8.4.1, @vitejs/plugin-react 6.3.1, typescript-eslint 8.74.0, eslint/@eslint/js 9.39.5, globals 17.15.0, @types/react 19.3.3, @types/react-dom 19.3.0, @types/node 24.19.4, eslint-plugin-react-refresh 0.5.8, puppeteer 24.43.1. Root: puppeteer 24.43.1, playwright 1.65.2.
- Spin Python: unchanged. `componentize-py` 0.25.1 is the latest release, and `spin-sdk` stays on 4.0.0 (5.0.0 targets the `spin:up/http-trigger@4.1.0` world).
- New `make coverage`: simplecov 0.22 for the Ruby CLI (`COVERAGE=1`) and cargo-llvm-cov for the brain, with reports in `coverage/`.

### Tests
- Ruby: 14 → 44 runs (scheduled hours, `make` behavior including `make coverage`, `@` range characterization, summary encoding, release check).
- Rust brain: 16 → 27. New suites: Spin API (5), web (16). Android JVM: 2 → 9.

## v0.6.2 - Gauge Layout Precision & August 2026 Ledger Sync (2026-09-01)

### Bug Fixes & Improvements

**Gauge UI & Layout:**
- Fixed numeric text clipping in `CarburetorGauge` by wrapping content height dynamically and positioning the numeric readout below the center needle pivot (`offset(y = 16.dp)`).
- Expanded Rolling Comp card dial container from `100.dp` to `120.dp` with center alignment to prevent boundary truncation.

**Historical Data Synchronization:**
- Synchronized Android assets (`history_summary.json`) with finalized August 2026 (`2026-08`) accounting data (`-2.26h`), bringing the 5-month historical lookback window into exact parity with the Web application (`-2.13h`).

## v0.6.1 - Rolling Comp Precision & History Asset Synchronization (2026-08-31)

### Bug Fixes & Improvements

**Rolling Comp Balance & Live Calculation:**
- Updated WASM brain (`moving_average.rs`) to always prioritize live `input.current_month_diff` for the view month, preventing stale balance calculations when months exist in the static history summary.
- Added comprehensive unit test (`test_history_summary_rolling_comp`) validating the 5-month historical lookback window plus current active month pacing.

**Historical Ledger Synchronization:**
- Synchronized `android/app/src/main/assets/history_summary.json` with July 2026 (`2026-07`) data to match `web/public/history_summary.json`.
- Updated `generate_summary.rb` to automatically output generated summaries to both Web public assets and Android assets.
- Fixed unused imports in `brain/src/raw_entry.rs`.

**Documentation & Workflow:**
- Documented the monthly month-close archival workflow (`make summary-json`) in `README.md` and `LEGACY.md` to clarify the cadence for auto-backfilling finalized months and synchronizing history across Web and Android assets.

## v0.6.0 - Daily Precision & Mixture Mastery (2026-05-19)

### New Features

**Daily Performance View:**
- Added "Daily" view toggle to the main trend chart, showing cumulative balance relative to an 8h/weekday target.
- **Dynamic Color Logic**: Workdays (M-F) turn green only at ≥8h; Weekends turn green for any work (>0h) to reward "clearing the books."
- **Reset Logic**: Cumulative balance now resets to 0.0h at the start of each month for better accuracy.
- **Context Awareness**: Shows last 3 days of the previous month only if they contain work, providing continuity during handoffs.
- Implemented robust local timezone normalization (America/New_York) to prevent evening work from rolling over to the next day.

**Enhanced "Make Six" Mixture:**
- Replaced the simple Fuel Gauge with a high-granularity 6-Day Stacked Bar Chart.
- Visualizes the "Fuel/Air" (Billable/Non-Billable) split for each day with an 8h target reference line.

**Dashboard Navigation:**
- Added Month Paging controls to step through historical data.
- Added a "Current" button to quickly return to the real-time month.

**Development Workflow:**
- Improved `spin watch` reliability with explicit directory patterns.
- Consolidated and silenced noisy debug logs in the data preparation phase.
- Added a build timestamp to the footer for easy version verification.

## v0.5.1 - Carburetor Robustness & Mobile Optimization

### New Features

**Automated History Management:**
- Added automatic backfilling for missing historical months in `generate_summary.rb`.
- Improved Makefile to ensure summary generation has consistent API access.
- Excluded live JSON data files from Git tracking to maintain clean repository state.

**Mobile-First Dashboard Improvements:**
- Implemented fully responsive layout for the Time Carburetor.
- Fixed table "blowouts" and overflow issues on small viewports.
- Normalized global CSS for better scaling and interactive feedback.
- Added `dashboard-mobile-debugger` skill using Puppeteer for visual regression testing.

**Accuracy & Reliability:**
- Fixed timezone-related edge cases in month boundary calculation (the "rollover" bug).
- Enhanced frontend data fetching with HTML detection and robust fallback logic.
- Improved Gauge and TrendChart rendering for better clarity on various devices.

## v0.5.0 - The Time Carburetor (Jubilee Release)

### New Features

**Real-time Performance Dashboard:**
- Transitioned from CLI-only reporting to a rich, interactive React/Vite dashboard.
- **Monthly Billable Balance**: High-visibility gauge showing performance against the current month's target.
- **Rolling Comp Balance**: Historical context (YTD) to track accumulated surplus or deficit.
- **Fuel Mixture (Make Six)**: Visualization of Billable vs. Non-billable split over the past 6 days.
- **Cumulative Trend Chart**: All-time performance visualization with moving average overlay.

**Spin Architecture:**
- Re-architected backend as a Wasm-based service using the Fermyon Spin framework.
- Combined static file serving with a Python-based API for live data proxying.
- Consolidated development workflow around `spin watch` for near-instant feedback.

**Interactive History Room:**
- Added modal views for detailed drill-down into historical performance.
- Daily activity breakdowns for past months.
- Enhanced data visualization using stylized SVG components.

### Implementation Notes

- Maintained the Ruby-based export scripts for data archival and summary pre-processing.
- Leveraged Vanilla CSS for maximum flexibility and modern aesthetic.
- Preserved historical accounting logic to ensure consistency with previous reports.

## v0.4.1 - Test Suite & CI

### New Features

**Comprehensive Test Suite:**
- Added automated tests for date range calculation (7 tests, 22 assertions)
- Added automated tests for filtering logic (7 tests, 33 assertions)
- Tests run without requiring API credentials
- Sub-millisecond execution time for fast feedback

**Continuous Integration:**
- Added GitHub Actions workflow for automated testing
- Tests run on all PRs and main branch commits
- Ruby gem caching for efficient CI builds
- 9-second CI execution time

**Test-friendly Enhancements:**
- Added test mode for easier unit testing
- Made methods accessible for testing without changing public API
- Added constructor options for dependency injection

**Documentation:**
- Added comprehensive test documentation in test/README.md
- Added `make test` target to Makefile
- Updated README with testing instructions

### Implementation Notes

- Used Minitest (Ruby stdlib) for minimal external dependencies
- Strategic focus on testing the most complex and critical logic
- Complete coverage for all 6 date range formats and 3 filtering modes
- Edge case handling discovered and validated during test development
- CI-ready design supporting future serverless migration

## v0.4.0 - Conference Travel Reporting

### New Features

**New Date Range Options:**
- `w` or `weekly` - Reports on past 7 days including today
- `6` or `six` - Reports on past 6 days excluding today

**Enhanced Filtering System:**
- `ONLY_NONBILLABLE=true` - Include ONLY #nonbillable entries (for travel/conference reporting)
- Maintains existing `INCLUDE_NONBILLABLE=true` for including all entries
- Default behavior unchanged (excludes #nonbillable entries)

**New Makefile Targets:**
- `make weekly` - Runs 7-day report with nonbillable-only filtering
- `make six` - Runs 6-day report including all entries

### Use Cases

This enhancement supports conference travel reporting where:
1. Most work is tagged #nonbillable during travel
2. Need to generate trip reports showing actual work performed
3. Progress tracking still based on 40-hour work week baseline
4. Separate reporting for different audiences (managers vs trip reports)

### Implementation Notes

- All environment variables parsed at initialization for cleaner code
- Progress calculation unchanged - still targets 8 hours/day, 40 hours/week
- Filter status clearly indicated in progress output
- Backward compatibility maintained for existing usage patterns

### Future Direction

Designed to support transition to serverless/web service architecture for:
- Automated report generation
- MCP server integration  
- Decoupled report consumption via APIs
- Integration with ChatGSFC for bullet-point summaries