# ROADMAP: RESTX

## Phase 1: Core cURL, Profiler & Client
- Implement `core/curl.rs`, `core/bench.rs`, `core/client.rs`, and `core/json_fmt.rs`.

## Phase 2: Native API Workstation GUI
- Implement `ui.rs` (`eframe`) with cURL import, JSON viewer, and Timing Waterfall bars.

## Phase 3: Verification & Release
- Unit test cURL parser and JSON indenter; build `--release` (`< 6 MB`).
