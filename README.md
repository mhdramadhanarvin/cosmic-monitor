# cosmic-monitor

Real-time system monitoring applet for COSMIC: CPU, memory, disk, temperature, and network usage at a glance.

<!-- screenshot: docs/screenshot.png -->

**Panel display** (updates every second):
```
[CPU icon] 25%  [Mem icon] 20%  [Disk icon] 15%  [Temp icon] 55°C  [RX icon] 1.2Mbps  [TX icon] 850Kbps
```

Click the applet to open a detailed popup showing per-core CPU, memory bar, all disks, temperature sensors, and network rates. Click again to close.

## Features

- **Panel icons + live values**: CPU %, Memory %, Disk %, Temperature (°C), Network rates (Mbps).
- **Detail popup**: Per-core CPU grid (4 columns), memory bar, per-disk stats, temperature sensors, network rates.
- **Warn/danger coloring**: Using theme colors—thresholds customizable in [docs/USAGE.md](docs/USAGE.md).
- **1-second refresh**: Real-time updates.

## Install

Requirements: COSMIC desktop, Rust stable ≥ 1.85.

Debian/Ubuntu one-liner:
```sh
sudo apt install -y libxkbcommon-dev pkg-config libwayland-dev libinput-dev libudev-dev libseat-dev libgbm-dev libegl-dev
```

Build and install:
```sh
cargo build --release
sudo install -Dm755 target/release/cosmic-monitor /usr/local/bin/cosmic-monitor
sudo install -Dm644 res/dev.zanemy.CosmicMonitor.desktop /usr/local/share/applications/dev.zanemy.CosmicMonitor.desktop
```

Enable: Settings → Desktop → Panel → Configure applets → add **Resource Monitor**. If not listed or after reinstall: `killall cosmic-panel`.

## Uninstall

```sh
sudo rm /usr/local/bin/cosmic-monitor /usr/local/share/applications/dev.zanemy.CosmicMonitor.desktop
killall cosmic-panel
```

## Documentation

| File | Contents |
|------|----------|
| [docs/USAGE.md](docs/USAGE.md) | Metrics, thresholds, troubleshooting, ideas |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Internals, extending |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Development workflow |
| [CHANGELOG.md](CHANGELOG.md) | Version history |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Community guidelines |

## License

GPL-3.0-only — see [LICENSE](LICENSE).
