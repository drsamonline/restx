# SPEC: RESTX (Native Desktop GUI API Client & HTTP Latency Profiler)

**Author:** Dr. Sohil Momin  
**Language:** Rust 2021  
**Mode:** **Native Desktop GUI** (`eframe`/`egui`)  
**Targets:** Windows 10/11 & Linux  
**Provenance:** Consolidates [`RESTX.md`](file:///G:/Users/Admin/Desktop/APPS/IDEAS/RESTX.md) and [`WEBSTAT.md`](file:///G:/Users/Admin/Desktop/APPS/IDEAS/WEBSTAT.md).  
**Budgets:** Binary `< 6 MB` | Peak RAM `< 28 MB`

---

## 1. GUI Design & Modules
Lightweight native API workstation (zero Electron):
- **Request Bar:** Method dropdown (`GET`, `POST`, `PUT`, `DELETE`, `PATCH`), URL input, **Send** button (`Ctrl+Enter`), and **Import cURL** button (`Ctrl+V` pastes raw Chrome/DevTools `curl`).
- **Left Pane:** Tabbed Headers key-value editor & JSON Body editor.
- **Right Pane:** Status code badge (`200 OK` green / `500` red), pretty-printed JSON response viewer with **Copy Body**, and a visual **Timing Waterfall** tab (`DNS`, `TCP`, `TLS`, `TTFB`, `Total Transfer` horizontal bars in ms).

## 2. Cargo Configuration (`Cargo.toml`)
- **Dependencies:** `eframe = "0.29"`, `ureq = "2.10"`, `arboard = "3.4"`.
- **Release Profile:** `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.

## 3. Acceptance Criteria
- Background HTTP worker keeps GUI responsive; cURL parser handles quoted headers & `-d` payloads.
- Unit tests verify `curl` parser, JSON formatter, and waterfall timing calculations.
