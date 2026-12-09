# Architecture

cosmic-ext-applet-monitor is a single-file COSMIC panel applet (Rust + libcosmic). This document describes the structure and how to extend it.

## Data Flow

```
Every 1 second (Tick subscription)
  ↓
System refresh (CPU, memory, disk, temperature, network)
  ↓
Compute rates (cpu_pct, rx_rate, tx_rate)
  ↓
View: render panel (icons + values) or detail popup
  ↓
In view(), compute mem %, disk %, temp max from sys/disks/comps
```

## App State

| Field | Type | Purpose |
|-------|------|---------|
| `core` | `cosmic::Core` | COSMIC framework state |
| `sys` | `System` | CPU, memory stats |
| `nets` | `Networks` | Network interfaces |
| `disks` | `Disks` | Mounted disks |
| `comps` | `Components` | Temperature sensors |
| `last` | `Instant` | Time of last refresh (for rate calc) |
| `cpu_pct` | `f32` | Global CPU % |
| `mem_pct` | `f32` | Memory usage % |
| `disk_pct` | `f32` | Root disk usage % |
| `temp_max` | `f32` | Maximum temperature (°C) |
| `disk_read` | `u64` | Bytes/s read from real disks |
| `disk_write` | `u64` | Bytes/s written to real disks |
| `rx_rate` | `u64` | Bytes/s received |
| `tx_rate` | `u64` | Bytes/s transmitted |
| `popup` | `Option<Id>` | Active popup window ID |
| `config` | `Config` | Current config (thresholds, visibility toggles, refresh rate) |
| `cfg_handler` | `Option<cosmic_config::Config>` | File handle for persistent config storage |
| `show_settings` | `bool` | Whether settings panel is visible in popup |
| `alerts` | `[Alert; 4]` | Alert state for CPU, Memory, Disk, Temperature (index 0–3) |

## Message Enum

| Variant | Purpose |
|---------|---------|
| `Tick` | Refresh system stats (fires every interval_secs) |
| `PopupClosed(Id)` | User closed detail popup |
| `Surface(cosmic::surface::Action<Message>)` | Popup open/close action |
| `Config(Config)` | Config watcher received updated config from cosmic_config |
| `SetConfig(Config)` | User changed a config value; validate and persist |
| `ToggleSettings` | User toggled settings panel visibility in popup |
| `OpenMonitor` | User clicked System Monitor button; spawn monitor_cmd |

## Thresholds & Levels

| Metric | Warn | Danger | Unit |
|--------|------|--------|------|
| CPU / Memory / Disk | 70% | 90% | % |
| Temperature | 70°C | 85°C | °C |

Level enum:

```rust
enum Level { Ok, Warn, Danger }

fn level(v: f32, warn: f32, danger: f32) -> Level
```

Color mapping (`tint` function):

| Level | Color |
|-------|-------|
| `Ok` | Default text |
| `Warn` | Theme warning color |
| `Danger` | Theme destructive/red color |

## Helper Functions

| Function | Returns | Purpose |
|----------|---------|---------|
| `level(v, warn, danger)` | `Level` | Categorize a value by thresholds |
| `tint(level)` | `cosmic::theme::Text` | Text color style for a level (Ok/Warn/Danger) |
| `icon_tint(level)` | `cosmic::theme::Svg` | Icon color style for a level (used in compact mode) |
| `warn_style(theme)` | `text::Style` | Warning text style (extracted from theme) |
| `danger_style(theme)` | `text::Style` | Danger text style |
| `used(disk)` | `u64` | Total - available bytes on disk |
| `fmt_gb(bytes)` | `String` | Format bytes as "X.X GB" (1000-based) |
| `fmt_rate(bytes_per_s)` | `String` | Format bytes/s as bits/s: "X.X Gbps", "X Mbps", etc. (1000-based); tested in `fmt_rate_units` |
| `fmt_bytes_rate(bytes_per_s)` | `String` | Format bytes/s as "X.X GB/s", "X.X MB/s", etc. (1000-based); tested in `fmt_bytes_rate_units` |
| `fmt_uptime(seconds)` | `String` | Format uptime as "3d 4h", "4h 12m", or "12m"; tested in `fmt_uptime_test` |
| `sensor_group(label)` | `String` | Friendly device name from sysinfo sensor label ("coretemp Core 0" → "CPU"); maps hwmon names to categories (CPU, GPU, NVMe, Wi-Fi, Battery, etc.); unknown devices return raw hwmon name. Tested in `sensor_group_test`. |
| `is_real_fs(fs, mount)` | `bool` | Check if filesystem is real (not tmpfs, squashfs, etc.) and not mounted at /boot, /snap, /var/snap, /run |
| `real_disks(disks)` | `Vec<&Disk>` | Filter disks to real filesystems, deduped by name |
| `bar(pct, level)` | `Element` | Progress bar with level-based color |
| `cpu_icon()` | `cosmic::widget::icon::Handle` | CPU icon from bundled SVG `res/cpu-symbolic.svg` |
| `mem_icon()` | `cosmic::widget::icon::Handle` | Memory icon from bundled SVG `res/memory-symbolic.svg` |
| `alert_step(alert, level, now, after)` | `bool` | State machine: if level == Danger and now - since >= after, fire (return true) and set fired flag; reset on Ok; re-arm only after Ok transition. Tested in `alert_step_test`. |
| `notify(summary)` | `Task<cosmic::Action<Message>>` | Fire D-Bus notification via org.freedesktop.Notifications with given summary; async, errors logged to stderr. |

## Panel Layout

**Standard mode** (default): One row of 6 icon + value pairs, 4px spacing within each pair, 12px between pairs:

```
[CPU icon] 25%  [Mem icon] 20%  [Disk icon] 15%  [Temp icon] 55°C  [RX icon] 1.2Mbps  [TX icon] 850Kbps
```

**Compact mode** (`config.compact = true`): Icon-only display, no text values, network rates omitted:

```
[CPU icon]  [Mem icon]  [Disk icon]  [Temp icon]
```

Both modes use the `pair` helper closure: compact renders only the colorized icon (via `icon_tint(level)`), standard renders an icon + text value row (via `tint(level)` for text color). Network rates (Rx/Tx) use `Level::Ok` (default text color) since they have no thresholds. Both modes wrapped in a button that toggles the detail popup on click.

### Popup Toggle Mechanism
- Button uses `on_press_with_rectangle` to capture click bounds.
- If `popup` is `Some(id)` → send `Message::Surface(destroy_popup(id))`.
- If `popup` is `None` → send `Message::Surface(app_popup::<App>(...))`:
  - Create new `Id::unique()` and store in `state.popup`.
  - Position popup using `get_popup_settings()` with anchor_rect calculated from button bounds.
  - Render popup content in a closure (see below).
- `on_close_requested(id)` callback sends `Message::PopupClosed(id)` to clear `state.popup`.
- `Message::Surface(a)` forwarded as `cosmic::Action::Surface(a)`.

## Detail Popup

Sections stacked vertically with dividers between (CPU, Memory, Disk, Temperature, Network):

### CPU Section
- Header: CPU icon + "CPU" text + fill space + percentage with level color
- Bar: progress bar matching level
- Caption: "N of M cores ≥ X%" (X = configurable warn threshold; only cores at or above this threshold are shown)
- Load average: "Load X.XX X.XX X.XX" (1-min, 5-min, 15-min)
- Per-core grid: 4 cores per row, only showing cores ≥ warn threshold, labeled "c<idx> <pct>%", colored by level (preserves real core indices)

### Memory Section
- Header: Mem icon + "Memory" + fill + percentage
- Bar: progress bar
- Caption: "X.X GB / Y.Y GB"
- Swap info (if available): "Swap X.X GB / Y.Y GB"

### Disk Section
(only if real disks exist)
- Header row: "Disk" + fill space + "R <rate>  W <rate>" (read/write I/O rates)
- Per-disk rows: mount point (left-aligned, 100px wide) + fill space + "X.X GB / Y.Y GB · Z%"
- Bar under each disk row

### Processes Section
(only if processes exist; sorted by CPU % desc, top 3)
- Heading: "Processes"
- Per-process rows: name (left-aligned, fill) + CPU % (48px) + memory in GB (64px)

### Temperature Section
(only if sensors expose temperature)
- Heading: "Temperature"
- Sensors are grouped by device via `sensor_group(label)` (e.g., multiple "coretemp" sensors → one "CPU" group showing max temp)
- Grouped rows: device name (100px fixed) + fill space + max temperature for that group, colored by level
- Shows up to 4 hottest device groups (sorted descending by temperature); if more than 4 groups, displays only top 4

### Network Section
- RX icon + rate + TX icon + rate (single left-aligned row, 8px spacing)

### Scrollable Layout
- The popup body (CPU, Memory, Disk, Processes, Temperature, Network sections) is wrapped in a `widget::scrollable` capped at 480px height.
- The footer (divider + uptime + buttons) remains pinned below the scrollable area and is always visible.
- Settings view: the header row (Settings title + Done button) is scrolled with settings rows in a 480px max-height container.
- Scrollbar is embedded (not floating) via `.spacing(8)` on the scrollable, so it takes its own layout space and never overlaps content.
- Both detail and settings views use 16px outer padding; spacing between header and content is 12px.

### Footer
- Divider
- Uptime: "Up 3d 4h" or "Up 4h 12m" or "Up 12m"
- System Monitor button (launches monitor_cmd)
- Settings gear button (toggles settings panel)

### Settings View

When `state.show_settings` is true, the popup displays a scrollable settings panel instead of metrics:

- **Header**: "Settings" title + "Done" button to close
- **Panel section**: togglers for Show CPU/memory/disk/temperature/network, Compact mode, and spin button for Refresh (s)
- **Thresholds section**: spin buttons for Usage warn/danger %, Temp warn/danger °C (all in range 0-100 or 0-150, step 5.0)
- **Alerts section**: toggler for Danger notifications, spin button for Notify after (s) (range 5-600, step 5)
- **System monitor command section**: text input for monitor_cmd (placeholder "cosmic-monitor"; System76's default monitor, not this applet's binary name)

Each toggler/spin button sends `Message::SetConfig(Config)` via closures that clone the config, modify one field, and validate (pct_danger >= pct_warn, temp_danger >= temp_warn, interval_secs ∈ [1,10]). Persistence is automatic via the config watcher subscription.

## Icons

### Bundled SVGs
- `res/cpu-symbolic.svg` — CPU (bundled as bytes in binary)
- `res/memory-symbolic.svg` — Memory (bundled)

**SVG Requirements**: Bundled SVGs must use only `fill="#000"` shapes, with holes created via `fill-rule="evenodd"`. Any white fills render solid after symbolic recolor.

### Theme Icons (symbolic, recolored by theme)
- `drive-harddisk-symbolic` — Disk
- `temperature-symbolic` — Temperature
- `network-receive-symbolic` — Download
- `network-transmit-symbolic` — Upload

**Note**: Icon colors use symbolic recolor; if an icon appears blank or miscolored, the theme may not expose the symbolic properly.

## Extending: Add a New Metric

1. **Add field to `App` struct**:
   ```rust
   my_metric: SomeType,
   ```

2. **Initialize in `init()`**:
   ```rust
   my_metric: Default::default(),
   ```

3. **Refresh in `update()` on `Tick` message**:
   ```rust
   self.my_metric = /* calculated from self.sys, self.disks, etc. */
   ```

4. **Render in panel** (in `view()` panel row section):
   - Add a row with icon + formatted value.
   - Calculate level and apply color with `tint()`.

5. **Add popup section** (in `view()` before `// Assemble popup` comment):
   - Add a column with heading, bar, details.
   - Apply level coloring consistently.

6. **Update docs**:
   - docs/USAGE.md: add metric to thresholds table.
   - docs/ARCHITECTURE.md: document the new field and logic.
   - CHANGELOG.md: note the addition under `[Unreleased]`.

7. **Test**:
   - If logic is non-trivial, add a test (e.g., `#[test] fn my_metric_calculation()`).
   - Run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test && cargo build --release`.

## Tests

Located at the end of `src/main.rs`:

- `fmt_rate_units` — Verify rate formatting (bps, Kbps, Mbps, Gbps)
- `level_boundaries` — Verify level thresholds (Ok/Warn/Danger)
- `fmt_gb_test` — Verify GB formatting

Run: `cargo test`.

## Desktop Entry

`res/dev.zanemy.CosmicMonitor.desktop`:
- App ID: `dev.zanemy.CosmicMonitor`
- Binary name: `cosmic-ext-applet-monitor`
- Keywords: COSMIC, Applet, CPU, Memory, Disk, Temperature, Network, Monitor
- Marked for panel discovery: `X-CosmicApplet=true`
