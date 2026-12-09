[← Back to README](../README.md)

# Usage Guide

## Metrics & Thresholds

| Metric | Warn | Danger | Unit | Notes |
|--------|------|--------|------|-------|
| CPU | 70% | 90% | % | Global usage across all cores |
| Per-Core CPU | 70% | 90% | % | Individual core usage shown in popup grid; only cores at or above warn threshold are displayed |
| Memory | 70% | 90% | % | Used / Total |
| Swap | — | — | GB | Shown in popup if available |
| Load Average | — | — | — | 1-min, 5-min, 15-min shown in popup CPU section |
| Disk (/) | 70% | 90% | % | Root partition; real filesystems (virtual/system mounts hidden), deduplicated by device shown in popup |
| Disk I/O | — | — | B/s | Read/Write rates shown in popup Disk section header |
| Processes (top 3) | — | — | % CPU, GB RAM | Sorted by CPU usage (highest first); shown in popup Processes section |
| Temperature | 70°C | 85°C | °C | Maximum across all sensors; popup shows up to 4 devices (CPU, GPU, NVMe, Wi-Fi, Battery, etc.) grouped by type, displaying max per group |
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

## Alerts

When a metric reaches **Danger** level and stays there for the configured duration (default 30s), a desktop notification fires once per metric. Alerts re-arm only after the metric returns to **Ok** level. This prevents notification spam during sustained high load while ensuring you're alerted to persistent problems.

**How it works:**
1. User enables "Danger notifications" in settings.
2. Each metric (CPU, Memory, Disk, Temperature) has its own alert state machine.
3. When a metric enters Danger and stays there for `Notify after (s)` seconds, one notification fires.
4. Continuing at Danger does not fire again.
5. If the metric drops to Warn or Ok, the timer resets.
6. Returning to Ok re-arms the alert for future Danger events.

**Example:** CPU at 92% (Danger). After 30s, a notification "CPU at 92%" appears once. CPU stays high; no more notifications. CPU drops to 65% (Ok), then spikes back to 93% — the alert fires again after 30s.

## Troubleshooting

| Issue | Solution |
|-------|----------|
| **Old 0.1 binary still present** | If upgrading from 0.1, the old binary at `/usr/local/bin/cosmic-monitor` may still run. Remove it: `sudo rm /usr/local/bin/cosmic-monitor`. |
| **Text stacked vertically / only "CPU" visible** | Applet window stuck at icon size. Fix lives in `view()`: `applet.autosize_window(..)` + `Wrapping::None`. Rebuild (`cargo build --release`), reinstall, then `killall cosmic-panel`. |
| **Applet not listed** | Ensure `.desktop` file is in `/usr/local/share/applications/`. Check with `ls -la /usr/local/share/applications/dev.zanemy.CosmicMonitor.desktop`. Run `killall cosmic-panel` to force a refresh. |
| **Applet crashes or won't load** | Run outside panel for debug logs: `RUST_LOG=debug cosmic-ext-applet-monitor`. Attach output to bug reports. |
| **Temperature shows 0°C** | No temperature sensors are exposed by sysinfo. Check with `ls /sys/class/hwmon/*/temp*_input` or `sensors` (lm-sensors package). |
| **Icon blank (Disk, Temp, Network)** | Theme lacks `drive-harddisk-symbolic`, `temperature-symbolic`, `network-receive-symbolic`, or `network-transmit-symbolic`. Install a full icon theme: `sudo apt install adwaita-icon-theme`. |

## Ideas for Future Work

- Persistent graphs/history of metrics over time (requires state/database).
- Config file for threshold customization (requires parsing/watching).
- Per-interface network selection (UI for filtering interfaces).
- Vertical panel layout support.
- i18n (internationalization).
