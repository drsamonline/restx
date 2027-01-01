# ARCHITECTURE: RESTX

## 1. Module Layout
```
src/
├── main.rs        # eframe::run_native entry point
├── ui.rs          # Request bar, Headers/Body tabs, Response + Timing Waterfall panes
└── core/
    ├── curl.rs    # Shell-aware cURL tokenizer & Request builder
    ├── bench.rs   # Discrete DNS/TCP/TTFB/Transfer microsecond profiler
    ├── client.rs  # Background ureq worker -> mpsc channel
    └── json_fmt.rs# Lightweight streaming JSON indenter
```
