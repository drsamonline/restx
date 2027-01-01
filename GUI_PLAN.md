# GUI_PLAN: RESTX (`eframe` / `egui` API Client & Latency Profiler)

**Skill Applied:** `rust-gui-architect` (`egui` / `eframe`)

## 1. Threading & Zero-Clone Architecture
- **Worker Thread (`std::thread` + `std::sync::mpsc`):** `ureq` HTTP requests and `bench` DNS/TCP/TLS/TTFB waterfall probes execute on a background thread, posting `ResponseBundle` + `ctx.request_repaint()`.
- **Zero Per-Frame Clones:** Formatted response body stored as `Arc<str>` and rendered via virtualized line chunks if large; waterfall bar widths use precomputed `f32` ratios.
- **Error Surfacing:** DNS/TCP/timeout errors and invalid cURL pastes display in a non-blocking alert bar; zero `.unwrap()`.

## 2. Layout & Visual Polish
- **Top Menu Bar:** `File` (`Import cURL`, `Clear`), `Theme Toggle`.
- **Top Request Bar:** Method dropdown + URL input + **Send** (`Ctrl+Enter`) + **Bench** buttons.
- **Central `CentralPanel`:** Horizontal split: Left = Tabbed Headers/Body editor; Right = Status badge (`200 OK` Green / `500` Red), **Response** (`Copy`) & **Timing Waterfall** (`egui::Painter` horizontal bars for DNS/TCP/TTFB/Total).
- **Bottom Status Bar:** Total latency (ms), payload size, worker state.
- **Visuals & Tokens:** `rounding = 4.0`, padding `vec2(10.0, 6.0)`, spacing `4/8/16/24px`.
