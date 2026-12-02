# -------------------------------------------------------------------------------------------------
# Advent of Code
# -------------------------------------------------------------------------------------------------

# --------------------------------------------------------------------------------------
# Current Year Targets
# --------------------------------------------------------------------------------------

.DEFAULT_GOAL := build
.PHONY: tests tests-slow tests-benches build bench

tests: tests-2026

tests-slow: tests-slow-2026

tests-benches: tests-benches-2026

build: build-2026

bench: bench-2026

# --------------------------------------------------------------------------------------
# Repository Targets
# --------------------------------------------------------------------------------------

.PHONY: unlock

make unlock:
	git-crypt unlock


# --------------------------------------------------------------------------------------
# 2026 Targets - parallel Rust (2026/rust) and Java (2026/java) solutions
# --------------------------------------------------------------------------------------

.PHONY: tests-2026 tests-2026-rust tests-2026-java tests-slow-2026 \
	tests-benches-2026 tests-benches-2026-rust tests-benches-2026-java \
	build-2026 build-2026-rust build-2026-java bench-2026 bench-2026-rust bench-2026-java \
	clean-2026 data-2026

AOC_2026_GRADLE := cd 2026/java && ./gradlew --quiet

tests-2026: tests-2026-rust tests-2026-java

tests-2026-rust:
	cargo test --package aoc26

tests-2026-java:
	$(AOC_2026_GRADLE) test

tests-slow-2026:
	cargo test --package aoc26 --features slow_tests
	$(AOC_2026_GRADLE) testSlow

tests-benches-2026: tests-benches-2026-rust tests-benches-2026-java

tests-benches-2026-rust:
	cargo test --package aoc26 --benches

# Compiles the JMH benchmarks (JMH has no quick run-once mode like Criterion's test mode).
tests-benches-2026-java:
	$(AOC_2026_GRADLE) jmhClasses

build-2026: build-2026-rust build-2026-java

build-2026-rust:
	cargo build --package aoc26 --release
	cd 2026 && ln -sf ../target/release/aoc26 aoc-rust

build-2026-java:
	$(AOC_2026_GRADLE) installDist
	cd 2026 && ln -sf java/build/install/aoc26/bin/aoc26 aoc-java

bench-2026: bench-2026-rust bench-2026-java

bench-2026-rust:
	cargo bench --package aoc26

# --rerun: Gradle otherwise skips the jmh task as up-to-date when nothing changed.
bench-2026-java:
	$(AOC_2026_GRADLE) jmh --rerun

clean-2026:
	cargo clean --package aoc26
	$(AOC_2026_GRADLE) clean
	rm -f 2026/aoc-rust 2026/aoc-java

# Create empty data files for a day: make data-2026 DAY=1
data-2026:
	@test -n "$(DAY)" || (echo "usage: make data-2026 DAY=<n>" && exit 1)
	mkdir -p 2026/data/day$(DAY)
	cd 2026/data/day$(DAY) && touch example.txt example-part1-answer.txt example-part2-answer.txt \
		input.txt input-part1-answer.txt input-part2-answer.txt


# --------------------------------------------------------------------------------------
# 2024 Targets
# --------------------------------------------------------------------------------------

.PHONY: tests-2024 tests-slow-2024 build-2024

AOC_2024_SOURCE_FILES := $(shell find 2024/rust -type f)

tests-2024:
	cargo test --package aoc24

tests-slow-2024:
	cargo test --package aoc24 --features slow_tests

tests-benches-2024:
	cargo test --package aoc24 --benches

build-2024: 2024/aoc

2024/aoc: target/release/aoc24
	cd 2024 && ln -sf ../target/release/aoc24 aoc

target/release/aoc24: $(AOC_2024_SOURCE_FILES)
	cargo build --package aoc24 --release

bench-2024:
	cargo bench --package aoc24


# --------------------------------------------------------------------------------------
# 2015 Targets
# --------------------------------------------------------------------------------------

.PHONY: tests-2015 tests-slow-2015 build-2015 clean-2015 data-2015

AOC_2015_GRADLE := cd 2015/java && ./gradlew --quiet

tests-2015:
	$(AOC_2015_GRADLE) test

tests-slow-2015:
	$(AOC_2015_GRADLE) testSlow

build-2015:
	$(AOC_2015_GRADLE) installDist
	cd 2015 && ln -sf java/build/install/aoc15/bin/aoc15 aoc

clean-2015:
	$(AOC_2015_GRADLE) clean
	rm -f 2015/aoc

# Create empty data files for a day: make data-2015 DAY=1
data-2015:
	@test -n "$(DAY)" || (echo "usage: make data-2015 DAY=<n>" && exit 1)
	mkdir -p 2015/data/day$(DAY)
	cd 2015/data/day$(DAY) && touch example.txt example-part1-answer.txt example-part2-answer.txt \
		input.txt input-part1-answer.txt input-part2-answer.txt
