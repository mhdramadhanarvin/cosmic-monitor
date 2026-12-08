# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Disk I/O rates (Read/Write) displayed in popup Disk section header.
- Filter virtual disks (tmpfs, squashfs, overlay, etc.) and system mounts (/boot, /snap, /run) from disk list.
- Swap usage displayed in popup Memory section (if system has swap).
- Load average (1-min, 5-min, 15-min) displayed in popup CPU section.
- System uptime displayed in popup footer as "Up 3d 4h" or "Up 4h 12m" etc.
- Top 5 processes by CPU usage displayed in popup Processes section (CPU%, memory per process).
- **Persistent config with cosmic-config**: thresholds, refresh rate, metric visibility, and system monitor command persisted across restarts.
- Settings button (gear icon) in popup footer to access configuration panel.
- System Monitor button in popup footer to launch external system monitor (configurable command).
- **Compact icon-only panel mode**: toggle `compact` in config to show only metric icons (no text values or network rates).
- Icon-tint function for coloring icons by level (OK/Warn/Danger) in compact mode.

### Changed
- Panel metrics now hidden/shown based on `show_cpu`, `show_mem`, `show_disk`, `show_temp`, `show_net` config toggles.
- Thresholds (`pct_warn`, `pct_danger`, `temp_warn`, `temp_danger`) now configurable; defaults in code match old constants.
- Refresh interval configurable (`interval_secs`, range 1-10s, default 1s).
- Disk row description: "real filesystems (virtual/system mounts hidden), deduplicated by device" instead of "all non-removable disks".
- Compute memory, disk, and temperature metrics in `update(Tick)` instead of `view()` for better separation of concerns. `view()` and popup now read from stored fields.
- Disk listings now use only real filesystems, deduplicated by disk name.
- Popup sections now all separated by dividers for consistent visual layout.
- Process list refreshed in `update(Tick)` only when popup is visible (CPU/memory refresh for top 5).

## [0.1.0] — 2026-12-08

### Added
- Panel applet showing CPU %, Memory %, Disk % (root partition), Temperature (max), Network rates (Rx/Tx).
- Color indicators: default theme text (OK < 70% / < 70°C), theme warning color (Warn ≥ 70% / ≥ 70°C), theme destructive color (Danger ≥ 90% / ≥ 85°C).
- Detail popup on click with:
  - Per-core CPU usage grid (4 columns).
  - Memory usage bar and GB totals.
  - Per-disk stats for all non-removable disks.
  - Per-sensor temperature readings.
  - Network rates (Rx/Tx).
- 1-second refresh interval.
- Thresholds as constants in `src/main.rs` (PCT_WARN, PCT_DANGER, TEMP_WARN, TEMP_DANGER).
- Unit tests for `fmt_rate`, `level_boundaries`, `fmt_gb`.
- GPL-3.0 license.
- Code of Conduct (Contributor Covenant 2.1).
- Contributing guide.
- Architecture documentation.
- CI workflow (format check, clippy, tests).
