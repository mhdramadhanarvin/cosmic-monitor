[← Back to README](../README.md)

# Usage Guide

## Metrics & Thresholds

| Metric | Warn | Danger | Unit | Notes |
|--------|------|--------|------|-------|
| CPU | 70% | 90% | % | Global usage across all cores |
| Per-Core CPU | 70% | 90% | % | Individual core usage shown in popup grid |
| Memory | 70% | 90% | % | Used / Total |
| Swap | — | — | GB | Shown in popup if available |
| Load Average | — | — | — | 1-min, 5-min, 15-min shown in popup CPU section |
| Disk (/) | 70% | 90% | % | Root partition; real filesystems (virtual/system mounts hidden), deduplicated by device shown in popup |
| Disk I/O | — | — | B/s | Read/Write rates shown in popup Disk section header |
| Processes (top 5) | — | — | % CPU, GB RAM | Sorted by CPU usage (highest first); shown in popup Processes section |
| Temperature | 70°C | 85°C | °C | Maximum across all sensors; individual sensors in popup |
| Uptime | — | — | — | Shown in popup footer as "Up 3d 4h" or similar |
| Network (Rx) | — | — | Mbps | Bits/s, 1000-based, excludes loopback |
| Network (Tx) | — | — | Mbps | Bits/s, 1000-based, excludes loopback |

### Settings

Open settings via the **gear icon** in the popup footer. Settings are persisted with cosmic-config and auto-reloaded. Config path: `~/.config/cosmic/dev.zanemy.CosmicMonitor/v1/`.

**Available settings:**
- **Panel**: Show CPU, memory, disk, temperature, network; compact (icons only); refresh interval (1-10s, default 1s)
- **Thresholds**: usage warn/danger % (default 70/90), temp warn/danger °C (default 70/85)
- **Alerts**: enable danger notifications, notify after (s) (default 30s, range 5-600s)
- **System monitor command**: executable to launch (default "cosmic-monitor")

## Troubleshooting

| Issue | Solution |
|-------|----------|
| **System Monitor button opens this applet instead** | Binary name collision: this applet is currently `cosmic-monitor`, but default monitor_cmd setting also uses that name. Workaround: reinstall after v0.2 (renamed to `cosmic-ext-applet-monitor`), or set System Monitor Command to a different monitor (e.g., `gnome-system-monitor`, `observatory`). |
| **Text stacked vertically / only "CPU" visible** | Applet window stuck at icon size. Fix lives in `view()`: `applet.autosize_window(..)` + `Wrapping::None`. Rebuild (`cargo build --release`), reinstall, then `killall cosmic-panel`. |
| **Applet not listed** | Ensure `.desktop` file is in `/usr/local/share/applications/`. Check with `ls -la /usr/local/share/applications/dev.zanemy.CosmicMonitor.desktop`. Run `killall cosmic-panel` to force a refresh. |
| **Applet crashes or won't load** | Run outside panel for debug logs: `RUST_LOG=debug cosmic-monitor`. Attach output to bug reports. |
| **Temperature shows 0°C** | No temperature sensors are exposed by sysinfo. Check with `ls /sys/class/hwmon/*/temp*_input` or `sensors` (lm-sensors package). |
| **Icon blank (Disk, Temp, Network)** | Theme lacks `drive-harddisk-symbolic`, `temperature-symbolic`, `network-receive-symbolic`, or `network-transmit-symbolic`. Install a full icon theme: `sudo apt install adwaita-icon-theme`. |

## Ideas for Future Work

- Persistent graphs/history of metrics over time (requires state/database).
- Config file for threshold customization (requires parsing/watching).
- Per-interface network selection (UI for filtering interfaces).
- Vertical panel layout support.
- i18n (internationalization).
