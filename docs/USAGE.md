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
| Disk (/) | 70% | 90% | % | Root partition; all non-removable disks shown in popup |
| Disk I/O | — | — | B/s | Read/Write rates shown in popup Disk section header |
| Processes (top 5) | — | — | % CPU, GB RAM | Sorted by CPU usage (highest first); shown in popup Processes section |
| Temperature | 70°C | 85°C | °C | Maximum across all sensors; individual sensors in popup |
| Uptime | — | — | — | Shown in popup footer as "Up 3d 4h" or similar |
| Network (Rx) | — | — | Mbps | Bits/s, 1000-based, excludes loopback |
| Network (Tx) | — | — | Mbps | Bits/s, 1000-based, excludes loopback |

### Customize Thresholds

Edit constants in `src/main.rs`:
- `PCT_WARN`, `PCT_DANGER` (CPU, Memory, Disk)
- `TEMP_WARN`, `TEMP_DANGER` (Temperature)

Rebuild and reinstall after editing.

## Troubleshooting

| Issue | Solution |
|-------|----------|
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
