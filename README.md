# restx

<!-- visual:start -->
<p align="center">
  <img src="assets/readme/card.svg" alt="restx: Native GUI API Client, cURL Importer & DNS/TCP/TTFB Latency Profiler" width="100%">
</p>
<!-- visual:end -->

Native GUI API Client, cURL Importer & DNS/TCP/TTFB Latency Profiler.

[![licence](https://img.shields.io/badge/licence-MIT-blue)](LICENSE) [![rust](https://img.shields.io/badge/rust-2021-orange)](Cargo.toml) [![platform](https://img.shields.io/badge/platform-windows%2010%20%2F%2011%20%C2%B7%20linux-lightgrey)](#build) [![mode](https://img.shields.io/badge/mode-native%20GUI-informational)](#what-it-does)

**Page:** https://drsamonline.github.io/restx/

## What it does

Lightweight native API workstation (zero Electron):
- **Request Bar:** Method dropdown (`GET`, `POST`, `PUT`, `DELETE`, `PATCH`), URL input, **Send** button (`Ctrl+Enter`), and **Import cURL** button (`Ctrl+V` pastes raw Chrome/DevTools `curl`).
- **Left Pane:** Tabbed Headers key-value editor & JSON Body editor.
- **Right Pane:** Status code badge (`200 OK` green / `500` red), pretty-printed JSON response viewer with **Copy Body**, and a visual **Timing Waterfall** tab (`DNS`, `TCP`, `TLS`, `TTFB`, `Total Transfer` horizontal bars in ms).

## Build

```
cargo build --release
cargo test
```

Release profile: `opt-level = "z"`, LTO, one codegen unit, `panic = "abort"`, stripped. Budgets: Binary `< 6 MB` | Peak RAM `< 28 MB`.

**Linux:** the same source builds on Ubuntu — CI runs check, test and a release build on `ubuntu-latest`, and the release carries a `restx-linux-x64.tar.gz`.

**Tests:** 4 passed — `cargo test`, run in CI on Windows and Linux.

## Docs

| File | Contents |
|---|---|
| [`SPEC.md`](SPEC.md) | Specification and acceptance criteria |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | Module layout |
| [`GUI_PLAN.md`](GUI_PLAN.md) | Window and screen plan |
| [`ROADMAP.md`](ROADMAP.md) | Phases |
| [`TASKS.md`](TASKS.md) | Task checklist |

## Licence

MIT. © 2026 Dr Sohil Momin.

---

## Support

**Sponsor:** [GitHub Sponsors](https://github.com/sponsors/drsamonline) · [Ko-fi](https://ko-fi.com/matneo) · [PayPal](https://paypal.me/drsohilmomin?locale.x=en_GB&country.x=IN) · [books](https://www.amazon.com/stores/author/B08ZT331LY/allbooks) · UPI `drsohilboi@ybl` — free, offline, no account

Nothing is gated behind it: no accounts, no tracking.
