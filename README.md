# sysmon

A terminal system monitor built in Rust.

Displays real-time CPU usage (global and per-core), memory, network I/O,
and a live process table — all in your terminal.

![sysmon screenshot](screenshot.png)

---

## Features

- **System info** — hostname, OS, kernel, CPU model, total RAM, uptime
- **Per-core CPU bars** — individual gauge for each logical core, color-coded by load
- **Global CPU & memory gauges** — green / yellow / red based on usage
- **Network I/O** — live download and upload rates, auto-scaled (B/s → KB/s → MB/s)
- **Process table** — sortable by CPU, memory, or name; scrollable with arrow keys
- **1-second refresh rate**
- **Cross-platform** — Linux, macOS, Windows

---

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `↑` / `↓` | Scroll process list |
| `s` | Cycle sort: CPU% → Memory → Name |
| `q` | Quit |

---

## Installation

Download the latest binary for your platform from the [Releases](https://github.com/ajaythxkur/sysmon/releases) page.

**Linux (x86_64)**
```bash
chmod +x sysmon-linux-x86_64
./sysmon-linux-x86_64

macOS
chmod +x sysmon-macos-aarch64
./sysmon-macos-aarch64

Windows — download sysmon-windows-x86_64.exe and run it in Windows Terminal.

---

Build from Source

Requires Rust 1.85+.

git clone https://github.com/ajaythxkur/sysmon.git
cd sysmon
cargo build --release
./target/release/sysmon

---

Notes

- Uptime on Windows may appear higher than expected due to Fast Startup (hybrid shutdown).
- Recommend a terminal at least 120 columns × 35 rows for the full layout.