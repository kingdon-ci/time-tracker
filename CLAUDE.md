# CLAUDE.md

This file provides guidance for AI assistants working in this repository.

## Development Commands

### Dashboard (Spin)
- `make spin-watch` - **Recommended Development Loop**. Runs exports, summary generation, builds frontend, and starts Spin with live reload.
- `make spin-up` - Build and start the production Spin app.
- `make spin-build` - Build the React frontend and Spin Wasm component.
- `make spin-deps` - Create/refresh the uv virtualenv (`legacy/spin-app/time-tracker-service/.venv`) that provides `componentize-py` and `spin-sdk`. The Spin targets call this automatically.

### Data Archival (Ruby)
- `make this` - Generate current month progress report (`this_month.csv`).
- `make weekly` - Generate 7-day report (nonbillable only).
- `make six` - Generate 6-day mixture report.
- `make summary-json` - Update `web/public/history_summary.json` (includes auto-backfill).
- `make release-check` - Gate before a tag: the Android history asset runs through the last closed month and is committed, and the version strings match the CHANGELOG.
- `make test` - Run the Ruby test suite for date/filtering logic.
- `make coverage` - Ruby coverage (simplecov, `COVERAGE=1`) and brain coverage (cargo-llvm-cov); HTML reports in `coverage/`. Needs `gem install --user-install simplecov -v '~> 0.22'`, `cargo install cargo-llvm-cov` and `rustup component add llvm-tools-preview`.

### Environment Setup
Required `.env.local`:
```bash
EARLY_API_KEY=your_api_key_here
EARLY_API_SECRET=your_api_secret_here
```

## Architecture

### Components
- **`web/`** - React/Vite/TypeScript frontend.
- **`legacy/spin-app/`** - Python-based Wasm API (Spin framework). The `componentize-py` CLI lives in the uv-managed `legacy/spin-app/time-tracker-service/.venv`; it is no longer installed through Homebrew.
- **`legacy/export.rb`** - Core Ruby logic for API interaction and CSV archival.
- **`legacy/generate_summary.rb`** - Pre-processes historical CSVs into JSON for the dashboard.
- **`history/`** - Source of truth for historical records (`YYYY_MM_history.csv`).

### Implementation Details
- **Timezone Handling**: Always use `America/New_York` for business day calculations.
- **Progress Calculation**: 8-hour workday standard (Mon-Fri).
- **Historical Consistency**: A legacy 8-hour discount exists for months before April 2026; do not modify historical logic to preserve past balances.
- **Live Data**: `web/public/*.json` are generated dynamically and excluded from Git.
- **Bundled History**: The Android app reads history only from `android/app/src/main/assets/history_summary.json`. Run `make summary-json` and commit that asset at each month close; the rolling comp sums the five calendar months before the view month and reports any that are missing.
- **Python toolchain**: `componentize-py`/`spin-sdk` are pinned in `legacy/spin-app/time-tracker-service/api/requirements.txt` and installed with `uv` into the Spin app's own `.venv`. `componentize-py` locates the app's dependencies via `VIRTUAL_ENV`, so Spin builds must run with that venv active.

## Alcove Pages
- **What**: Alcove is private page hosting on the home network (host `chudmax`, http://alcove.chudmax:8090). Pages made for this repo are published there with the `publish_page` tool of the `alcove@urmanac` plugin, never to claude.ai.
- **This repo's page**: "Time Tracker in C4", page id `3x2dcvuca4eq5y2x`, source `.claude/alcove/time-tracker-c4.html`. It holds the "How it works" explainer and the C4 diagrams.
- **How**: Follow the `alcove-page` skill (`.claude/skills/alcove-page/SKILL.md`) for plugin setup, local preview (`alcove-page` in `.claude/launch.json`, port 8791), publishing and the checksum check. These three files are tracked; the rest of `.claude/` (worktrees, local settings) is machine-local and ignored. Commit the page source with the publish, so the tracked file is the one that is live.
- **Approvals**: Each page is served from its own generated subdomain (`<page id>.alcove.chudmax:8090`). The desktop app's browser asks the owner before it reads a page there or runs JavaScript on it. The JavaScript prompt offers only "Deny" and "Allow once", so it returns on every JavaScript call. This is intended: the owner has decided not to add Alcove to Allowed sites, so do not ask for that or work around it. Do the checking on localhost, confirm the published copy by checksum, and open the live page only when a look at the real host is needed, in as few calls as possible. Publishing with `publish_page` is separate from those browser prompts: it runs without a prompt while the owner's allow rule `mcp__plugin_alcove_alcove__*` is in `~/.claude/settings.json`. Claude does not add or change that rule.

## Testing Standards
- Ruby logic: Tested in `test/` using Minitest.
- Dashboard: Visual regression testing via `dashboard-mobile-debugger` skill (Puppeteer).
