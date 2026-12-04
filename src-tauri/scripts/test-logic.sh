#!/usr/bin/env sh
# Testet die abhängigkeitsfreie Logikschicht ohne Tauri/Crates (schnell, offline).
set -e
cd "$(dirname "$0")/../src/logic"
rustc --edition 2021 --crate-name wrath_logic --test mod.rs -o /tmp/wrath_logic_tests
/tmp/wrath_logic_tests
