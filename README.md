# cosmic-monitor

COSMIC panel applet showing live system resource usage as one line of text:

```
CPU 25%  Mem 20%  ↓12Kbps ↑120Kbps
```

Updates every second. Written in Rust with [libcosmic](https://github.com/pop-os/libcosmic) and [sysinfo](https://crates.io/crates/sysinfo).

## Requirements

- COSMIC desktop (tested on Pop!_OS 26.04)
- Rust toolchain (edition 2024)
- `libxkbcommon-dev`, `pkg-config`

## Build & test

```sh
cargo test             # fmt_rate unit test
cargo build --release  # first build is slow: libcosmic compiles from git
```

## Install

```sh
sudo install -Dm755 target/release/cosmic-monitor /usr/local/bin/cosmic-monitor
sudo install -Dm644 res/dev.zanemy.CosmicMonitor.desktop /usr/local/share/applications/dev.zanemy.CosmicMonitor.desktop
```

Then **Settings → Desktop → Panel → Configure applets → add "Resource Monitor"**.
If missing from the list, or after reinstalling a new build: `killall cosmic-panel` (panel respawns and reloads applets).

## Uninstall

```sh
sudo rm /usr/local/bin/cosmic-monitor /usr/local/share/applications/dev.zanemy.CosmicMonitor.desktop
killall cosmic-panel
```

## How metrics are computed

| Metric | Source | Notes |
|--------|--------|-------|
| CPU | `System::global_cpu_usage()` | average over all cores since last tick |
| Mem | `used_memory / total_memory` | excludes cache/buffers |
| ↓ / ↑ | `Networks` `received()` / `transmitted()` | sum of all interfaces except `lo`, bytes since last tick ÷ elapsed seconds |

Network rates shown in **bits/s**, 1000-based: `bps`, `Kbps`, `Mbps`, `Gbps` (see `fmt_rate`).

## Layout

```
Cargo.toml                              deps: libcosmic (applet, tokio, wayland), sysinfo (system, network)
src/main.rs                             whole applet: model, 1s tick subscription, view, fmt_rate + test
res/dev.zanemy.CosmicMonitor.desktop    X-CosmicApplet=true entry the panel discovers
```

App ID: `dev.zanemy.CosmicMonitor`. Binary: `cosmic-monitor`.

## Troubleshooting

- **Text stacked vertically / only "CPU" visible** — applet window stuck at icon size. Fixed by wrapping the button in `applet.autosize_window(..)` and setting `Wrapping::None` on the label (`view()` in `src/main.rs`). Rebuild, reinstall, `killall cosmic-panel`.
- **Applet not listed** — check `.desktop` installed under `/usr/local/share/applications/` and `killall cosmic-panel`.
- **Run outside panel for debugging** — `RUST_LOG=debug cosmic-monitor` from a terminal.

## Not implemented (ideas)

Click popup with graphs, config (interval, metrics shown, units), per-interface selection, vertical panel layout, i18n.
