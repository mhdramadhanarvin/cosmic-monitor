# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] — 2026-12-09

### Added
- Desktop notifications on sustained danger: each metric (CPU, Memory, Disk, Temperature) fires one notification after N seconds in Danger level, re-arms after returning to Ok. Toggle + delay in settings.
- Compact icon-only panel mode (icons colored by level).
- Virtual and system filesystems hidden from disk list.
- Disk I/O rates (Read/Write) in popup Disk section.
- Swap usage in popup Memory section (if available).
- Load average (1-min, 5-min, 15-min) in popup CPU section.
- System uptime in popup footer (e.g. "Up 3d 4h").
- Top 5 processes by CPU in popup Processes section.
- Persistent config (cosmic-config): thresholds, refresh rate, metric visibility, system monitor command.
- Settings panel (gear icon): toggles for metrics and compact mode, spin buttons for thresholds/refresh rate, notifications config.
- System Monitor button in popup footer to launch external monitor (configurable).
- Packaging: `justfile`, `.deb` and tarball via GitHub Releases on tag, AUR PKGBUILD (untested).

### Changed
- Binary renamed to `cosmic-ext-applet-monitor` (was `cosmic-monitor`, which clashed with COSMIC System Monitor).
- Panel metrics visibility now configurable via `show_cpu`, `show_mem`, `show_disk`, `show_temp`, `show_net` toggles.
- Thresholds (`pct_warn`, `pct_danger`, `temp_warn`, `temp_danger`) configurable; defaults match v0.1 constants.
- Refresh interval configurable (1–10s, default 1s).
- Disk listings filtered (real filesystems only, deduplicated by name, virtual/system mounts excluded).
- Popup sections consistently separated by dividers.
- Process list refreshed only when popup is visible.
- Popup body scrolls (480px max height) while footer remains pinned and always visible.
- CPU grid now shows only cores at or above warn threshold, keeping real core indices.
- Temperature section groups sensors by device (CPU, GPU, NVMe, Wi-Fi, Battery, etc.), shows max per group, limited to 4 hottest devices.
- Processes section now shows top 3 (was top 5) for compact popups.
- Settings view: header row (Settings/Done button) pinned at top, settings scrollable below (480px max).
- Popup scrollbar no longer overlaps content; settings view padded.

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
