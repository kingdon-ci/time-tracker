.PHONY: setup build-brain test-brain test-ruby test test-spin test-web test-all test-android build install \
	lint format clean all help prep-data spin-deps spin-build spin-up spin-watch today weekly six run \
	this this_month.csv summary-json coverage coverage-ruby coverage-brain release-check

# Plain `make` is the everyday CLI report: how this month is going.
.DEFAULT_GOAL := this

# uv-managed virtualenv used by the legacy Spin Python component build
SPIN_VENV := legacy/spin-app/time-tracker-service/.venv

# Detect Android Studio JBR path on macOS
AS_JDK := /Applications/Android Studio.app/Contents/jbr/Contents/Home/bin
ifeq ($(shell uname), Darwin)
  ifeq ($(shell [ -d "$(AS_JDK)" ] && echo yes), yes)
    export PATH := $(AS_JDK):$(PATH)
  endif
endif

all: build

help:
	@echo "Usage: make [target]    (no target = make this)"
	@echo ""
	@echo "CLI reports (Ruby; reads .env.local):"
	@echo "  this          Current month progress -> this_month.csv (default; always re-exports)"
	@echo "  today         Today and the previous workday -> today.csv"
	@echo "  weekly        Past 7 days, nonbillable only -> weekly.csv"
	@echo "  six           Past 6 days, billable + nonbillable -> six.csv"
	@echo "  run           Last month -> output.csv"
	@echo "  summary-json  Rebuild history_summary.json for web and Android (backfills finished months)"
	@echo ""
	@echo "Dashboard (Spin + React web):"
	@echo "  spin-watch    Export data, build, and serve with live reload (recommended)"
	@echo "  spin-up       Export data, build, and serve"
	@echo "  spin-build    Build the web frontend and the Spin Python component"
	@echo "  spin-deps     Create/refresh the uv venv with componentize-py and spin-sdk"
	@echo "  prep-data     Export this month, six days, and the history summary as JSON"
	@echo ""
	@echo "Android (Rust brain + Kotlin app):"
	@echo "  setup         Add the wasm32-wasip1 Rust target"
	@echo "  build-brain   Build brain.wasm into the Android assets"
	@echo "  build         Test the brain and app, then assemble the debug APK (also: make all)"
	@echo "  install       Build and install the debug APK on a connected device"
	@echo "  lint          cargo clippy + Android lint"
	@echo "  format        cargo fmt"
	@echo ""
	@echo "Tests:"
	@echo "  test          Ruby CLI tests (what CI runs)"
	@echo "  test-brain    Rust brain tests"
	@echo "  test-spin     Spin API (Python) tests"
	@echo "  test-web      Web dashboard tests (node --test)"
	@echo "  test-android  Android JVM tests against a fresh brain.wasm"
	@echo "  test-all      Ruby, brain, Spin and web tests (Android excluded: slow)"
	@echo "  coverage      Ruby (simplecov) and brain (cargo-llvm-cov) coverage -> coverage/"
	@echo ""
	@echo "Release:"
	@echo "  release-check Before tagging: history asset through last month and committed, versions agree"
	@echo ""
	@echo "Housekeeping:"
	@echo "  clean         Remove reports, generated JSON, and build outputs"
	@echo "  help          Show this help"

setup:
	rustup target add wasm32-wasip1

build-brain:
	cd brain && cargo build --target wasm32-wasip1 --release
	mkdir -p android/app/src/main/assets
	cp brain/target/wasm32-wasip1/release/time_tracker_brain.wasm android/app/src/main/assets/brain.wasm

test-brain:
	cd brain && cargo test

test-ruby:
	ruby legacy/test/run_tests.rb

test: test-ruby

test-spin:
	python3 -I -m unittest discover -s legacy/spin-app/time-tracker-service/api

test-web:
	cd web && npm test

test-all: test-ruby test-brain test-spin test-web

# Coverage reports land in coverage/ruby and coverage/brain/html.
# Needs: gem install --user-install simplecov -v '~> 0.22' (or bundle install),
#        cargo install cargo-llvm-cov && rustup component add llvm-tools-preview
coverage: coverage-ruby coverage-brain

coverage-ruby:
	COVERAGE=1 ruby legacy/test/run_tests.rb

coverage-brain:
	cd brain && cargo llvm-cov --html --output-dir ../coverage/brain
	cd brain && cargo llvm-cov report --summary-only

test-android: build-brain
	cd android && chmod +x gradlew && ./gradlew test --no-daemon

build: test-brain test-android
	cd android && chmod +x gradlew && ./gradlew assembleDebug --no-daemon

install: build
	cd android && ./gradlew installDebug --no-daemon

lint:
	cd brain && cargo clippy --target wasm32-wasip1 -- -D warnings
	cd android && ./gradlew lint --no-daemon

format:
	cd brain && cargo fmt

clean:
	cd brain && cargo clean || true
	cd android && ./gradlew clean --no-daemon || true
	rm -f android/app/src/main/assets/brain.wasm
	rm -f this_month.csv output.csv six.csv weekly.csv today.csv
	rm -f web/public/data.json web/public/six.json web/public/history_summary.json
	rm -rf web/dist coverage

prep-data:
	@echo "Preparing dashboard data..."
	@set -a && . ./.env.local && set +a && \
	INCLUDE_NONBILLABLE=true OUTPUT_FILE=web/public/data.json ruby legacy/export.rb ^ && \
	INCLUDE_NONBILLABLE=true OUTPUT_FILE=web/public/six.json ruby legacy/export.rb 6 && \
	ruby legacy/generate_summary.rb

# Create/refresh the Python env that provides `componentize-py` for spin build
spin-deps:
	test -d $(SPIN_VENV) || uv venv $(SPIN_VENV) --python 3.12
	uv pip install --python $(SPIN_VENV) -r legacy/spin-app/time-tracker-service/api/requirements.txt

spin-build: prep-data spin-deps
	cd web && npm run build
	. $(SPIN_VENV)/bin/activate && cd legacy/spin-app/time-tracker-service && spin build

spin-up: prep-data spin-build
	@set -a && . ./.env.local && set +a && \
	. $(SPIN_VENV)/bin/activate && \
	cd legacy/spin-app/time-tracker-service && \
	spin up --variable early_api_key=$$EARLY_API_KEY --variable early_api_secret=$$EARLY_API_SECRET

spin-watch: prep-data spin-deps
	@set -a && . ./.env.local && set +a && \
	. $(SPIN_VENV)/bin/activate && \
	cd legacy/spin-app/time-tracker-service && \
	spin watch --variable early_api_key=$$EARLY_API_KEY --variable early_api_secret=$$EARLY_API_SECRET

today:
	./legacy/hack/today.sh

weekly:
	./legacy/hack/weekly.sh

six:
	./legacy/hack/six.sh

run:
	./legacy/hack/runme.sh

# Phony on purpose: an existing this_month.csv must never make this a no-op.
this:
	./legacy/hack/this-month.sh

this_month.csv: this

summary-json:
	@set -a && . ./.env.local && set +a && \
	ruby legacy/generate_summary.rb

# The gate before a tag: fails when the Android history asset is behind or
# uncommitted, or when the version strings and the CHANGELOG disagree.
release-check:
	@ruby legacy/release_check.rb
