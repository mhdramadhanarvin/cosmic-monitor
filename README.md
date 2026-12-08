# cosmic-ext-applet-monitor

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

**Option 1: .deb or tarball** (recommended)

Download from [GitHub Releases](https://github.com/mhdramadhanarvin/cosmic-monitor/releases):
```sh
sudo apt install ./cosmic-ext-applet-monitor_0.2.0_amd64.deb
killall cosmic-panel
```

For tarball: `tar xzf cosmic-ext-applet-monitor-*.tar.gz && cd cosmic-ext-applet-monitor-*/ && sudo just bin-src=cosmic-ext-applet-monitor install && killall cosmic-panel`

**Option 2: Build with just**
```sh
just build-release
sudo just install
killall cosmic-panel
```

Enable: Settings → Desktop → Panel → Configure applets → add **Resource Monitor**.

## Uninstall

```sh
sudo just uninstall
killall cosmic-panel
```

Or manually:
```sh
sudo rm /usr/local/bin/cosmic-ext-applet-monitor /usr/local/share/applications/dev.zanemy.CosmicMonitor.desktop
killall cosmic-panel
```

## Upgrading from 0.1

If upgrading from 0.1 (binary was `cosmic-monitor`), remove the old binary:
```sh
sudo rm /usr/local/bin/cosmic-monitor
killall cosmic-panel
```

Then install v0.2.0 as above.

## Documentation

- [USAGE.md](docs/USAGE.md) — Metrics, thresholds, troubleshooting
- [ARCHITECTURE.md](docs/ARCHITECTURE.md) — Internals, extending
- [CHANGELOG.md](CHANGELOG.md) — Version history

## License

GPL-3.0-only — see [LICENSE](LICENSE).
