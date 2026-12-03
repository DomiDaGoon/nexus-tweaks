#!/usr/bin/env sh
# Testet die abhängigkeitsfreie Logikschicht ohne Tauri/Crates (schnell, offline).
set -e
cd "$(dirname "$0")/../src/logic"
rustc --edition 2021 --crate-name nexus_logic --test mod.rs -o /tmp/nexus_logic_tests
/tmp/nexus_logic_tests
