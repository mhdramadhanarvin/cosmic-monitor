// SPDX-License-Identifier: GPL-3.0-only

use std::time::{Duration, Instant};

use cosmic::cosmic_config::cosmic_config_derive::CosmicConfigEntry as CosmicConfigEntryDerive;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::window::Id;
use cosmic::iced::{Rectangle, Subscription, time};
use cosmic::prelude::*;
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::widget;
use serde::{Deserialize, Serialize};
use sysinfo::{Components, Disks, Networks, System};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, CosmicConfigEntryDerive)]
#[version = 1]
struct Config {
    pct_warn: f32,
    pct_danger: f32,
    temp_warn: f32,
    temp_danger: f32,
    interval_secs: u64,
    show_cpu: bool,
    show_mem: bool,
    show_disk: bool,
    show_temp: bool,
    show_net: bool,
    compact: bool,
    notify: bool,
    notify_after_secs: u64,
    monitor_cmd: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            pct_warn: 70.0,
            pct_danger: 90.0,
            temp_warn: 70.0,
            temp_danger: 85.0,
            interval_secs: 1,
            show_cpu: true,
            show_mem: true,
            show_disk: true,
            show_temp: true,
            show_net: true,
            compact: false,
            notify: true,
            notify_after_secs: 30,
            // COSMIC System Monitor (System76), not this applet
            monitor_cmd: "cosmic-monitor".to_string(),
        }
    }
}

struct App {
    core: cosmic::Core,
    sys: System,
    nets: Networks,
    disks: Disks,
    comps: Components,
    last: Instant,
    cpu_pct: f32,
    mem_pct: f32,
    disk_pct: f32,
    temp_max: f32,
    disk_read: u64,
    disk_write: u64,
    rx_rate: u64,
    tx_rate: u64,
    popup: Option<Id>,
    config: Config,
    cfg_handler: Option<cosmic_config::Config>,
    show_settings: bool,
    alerts: [Alert; 4],
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    PopupClosed(Id),
    Surface(cosmic::surface::Action<Message>),
    Config(Config),
    #[allow(dead_code)]
    SetConfig(Config),
    ToggleSettings,
    OpenMonitor,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Level {
    Ok,
    Warn,
    Danger,
}

#[allow(dead_code)]
fn icon_tint(l: Level) -> cosmic::theme::Svg {
    match l {
        Level::Ok => cosmic::theme::Svg::Default,
        Level::Warn => cosmic::theme::Svg::custom(|t| cosmic::iced::widget::svg::Style {
            color: Some(t.cosmic().warning_color().into()),
        }),
        Level::Danger => cosmic::theme::Svg::custom(|t| cosmic::iced::widget::svg::Style {
            color: Some(t.cosmic().destructive_color().into()),
        }),
    }
}

fn level(v: f32, warn: f32, danger: f32) -> Level {
    if v >= danger {
        Level::Danger
    } else if v >= warn {
        Level::Warn
    } else {
        Level::Ok
    }
}

fn fmt_gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1e9)
}

fn warn_style(t: &cosmic::Theme) -> cosmic::iced::widget::text::Style {
    let warning = t.cosmic().warning_color();
    cosmic::iced::widget::text::Style {
        color: Some(warning.into()),
        selected_fill: Default::default(),
        selected_text_color: None,
    }
}

fn danger_style(t: &cosmic::Theme) -> cosmic::iced::widget::text::Style {
    let destructive = t.cosmic().destructive_color();
    cosmic::iced::widget::text::Style {
        color: Some(destructive.into()),
        selected_fill: Default::default(),
        selected_text_color: None,
    }
}

fn tint(l: Level) -> cosmic::theme::Text {
    match l {
        Level::Ok => cosmic::theme::Text::Default,
        Level::Warn => cosmic::theme::Text::Custom(warn_style),
        Level::Danger => cosmic::theme::Text::Custom(danger_style),
    }
}

fn used(d: &sysinfo::Disk) -> u64 {
    d.total_space().saturating_sub(d.available_space())
}

/// Skip pseudo/virtual filesystems and system mounts.
fn is_real_fs(fs: &str, mount: &str) -> bool {
    const FS: [&str; 6] = [
        "tmpfs", "devtmpfs", "squashfs", "overlay", "efivarfs", "ramfs",
    ];
    const MOUNTS: [&str; 4] = ["/boot", "/snap", "/var/snap", "/run"];
    !FS.contains(&fs) && !MOUNTS.iter().any(|m| mount.starts_with(m))
}

/// Filter to only real (non-virtual) filesystems, deduped by name.
fn real_disks(disks: &Disks) -> Vec<&sysinfo::Disk> {
    let mut seen = std::collections::HashSet::new();
    let mut result = Vec::new();
    for disk in disks.list() {
        let fs = disk.file_system().to_string_lossy();
        let mount = disk.mount_point().to_string_lossy();
        if is_real_fs(&fs, &mount) && disk.total_space() > 0 {
            let name = disk.name();
            if seen.insert(name) {
                result.push(disk);
            }
        }
    }
    result
}

/// Bytes/s to a short string, 1000-based units.
fn fmt_bytes_rate(b: u64) -> String {
    let b = b as f64;
    match b {
        b if b >= 1e9 => format!("{:.1} GB/s", b / 1e9),
        b if b >= 1e6 => format!("{:.1} MB/s", b / 1e6),
        b if b >= 1e3 => format!("{:.0} KB/s", b / 1e3),
        b => format!("{b:.0} B/s"),
    }
}

/// Seconds to "3d 4h", "4h 12m" or "12m".
fn fmt_uptime(s: u64) -> String {
    let (d, h, m) = (s / 86400, s % 86400 / 3600, s % 3600 / 60);
    if d > 0 {
        format!("{d}d {h}h")
    } else if h > 0 {
        format!("{h}h {m}m")
    } else {
        format!("{m}m")
    }
}

/// Friendly device name from a sysinfo sensor label ("coretemp Core 0" -> "CPU").
/// ponytail: device map is hand-written, unknown devices show raw hwmon name; add entries when users report them.
fn sensor_group(label: &str) -> String {
    let dev = label.split_whitespace().next().unwrap_or("");
    match dev {
        "coretemp" | "k10temp" | "zenpower" | "cpu_thermal" => "CPU",
        "amdgpu" | "nouveau" | "radeon" => "GPU",
        "nvme" => "NVMe",
        "acpitz" => "Board",
        d if d.starts_with("iwlwifi") => "Wi-Fi",
        d if d.starts_with("BAT") => "Battery",
        d => d,
    }
    .to_string()
}

fn cpu_icon() -> cosmic::widget::icon::Handle {
    cosmic::widget::icon::from_svg_bytes(include_bytes!("../res/cpu-symbolic.svg").as_slice())
        .symbolic(true)
}

fn mem_icon() -> cosmic::widget::icon::Handle {
    cosmic::widget::icon::from_svg_bytes(include_bytes!("../res/memory-symbolic.svg").as_slice())
        .symbolic(true)
}

fn bar<'a>(pct: f32, l: Level) -> Element<'a, Message> {
    use cosmic::iced::widget::progress_bar::Catalog;
    use cosmic::theme::ProgressBar;
    let class = match l {
        Level::Ok => ProgressBar::Primary,
        Level::Danger => ProgressBar::Danger,
        // Primary track/border, warning-colored fill
        Level::Warn => ProgressBar::custom(|t: &cosmic::Theme| {
            let mut s = t.style(&ProgressBar::Primary);
            s.bar = cosmic::iced::Color::from(t.cosmic().warning_color()).into();
            s
        }),
    };
    cosmic::iced::widget::progress_bar(0.0..=100.0, pct.clamp(0.0, 100.0))
        .class(class)
        .into()
}

impl cosmic::Application for App {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "dev.zanemy.CosmicMonitor";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(core: cosmic::Core, _: ()) -> (Self, Task<cosmic::Action<Message>>) {
        let mut sys = System::new();
        sys.refresh_cpu_usage();
        sys.refresh_memory();

        let cfg_handler = cosmic_config::Config::new(Self::APP_ID, Config::VERSION).ok();
        let config = cfg_handler
            .as_ref()
            .map(|h| Config::get_entry(h).unwrap_or_else(|(_, c)| c))
            .unwrap_or_default();

        let app = App {
            core,
            sys,
            nets: Networks::new_with_refreshed_list(),
            disks: Disks::new_with_refreshed_list(),
            comps: Components::new_with_refreshed_list(),
            last: Instant::now(),
            cpu_pct: 0.0,
            mem_pct: 0.0,
            disk_pct: 0.0,
            temp_max: 0.0,
            disk_read: 0,
            disk_write: 0,
            rx_rate: 0,
            tx_rate: 0,
            popup: None,
            config,
            cfg_handler,
            show_settings: false,
            alerts: Default::default(),
        };
        (app, Task::none())
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            time::every(Duration::from_secs(self.config.interval_secs.max(1)))
                .map(|_| Message::Tick),
            self.core
                .watch_config::<Config>(Self::APP_ID)
                .map(|u| Message::Config(u.config)),
        ])
    }

    fn update(&mut self, message: Message) -> Task<cosmic::Action<Message>> {
        match message {
            Message::Tick => {
                self.sys.refresh_cpu_usage();
                self.sys.refresh_memory();
                self.disks.refresh(true);
                self.comps.refresh(true);
                self.nets.refresh(true);

                // ponytail: only refresh processes when popup is open; first tick after popup opens
                // shows 0% (sysinfo needs two samples). Keep refreshing always if that bothers users.
                if self.popup.is_some() {
                    self.sys.refresh_processes_specifics(
                        sysinfo::ProcessesToUpdate::All,
                        true,
                        sysinfo::ProcessRefreshKind::nothing()
                            .with_cpu()
                            .with_memory(),
                    );
                }

                let secs = self.last.elapsed().as_secs_f64().max(0.001);
                self.last = Instant::now();

                self.cpu_pct = self.sys.global_cpu_usage();

                // Compute memory percentage
                self.mem_pct = (self.sys.used_memory() as f64
                    / self.sys.total_memory().max(1) as f64
                    * 100.0) as f32;

                // Compute root disk percentage
                self.disk_pct = {
                    let real = real_disks(&self.disks);
                    let mut pct = 0.0;
                    for disk in &real {
                        if disk.mount_point().to_string_lossy() == "/" {
                            pct = (used(disk) as f64 / disk.total_space().max(1) as f64 * 100.0)
                                as f32;
                            break;
                        }
                    }
                    if pct == 0.0 && !real.is_empty() {
                        pct = (used(real[0]) as f64 / real[0].total_space().max(1) as f64 * 100.0)
                            as f32;
                    }
                    pct
                };

                // Compute max temperature
                self.temp_max = self
                    .comps
                    .iter()
                    .filter_map(|c| c.temperature())
                    .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
                    .unwrap_or(0.0);

                // Compute disk I/O rates
                let real = real_disks(&self.disks);
                let (read, write) = real.iter().fold((0u64, 0u64), |(r, w), disk| {
                    let usage = disk.usage();
                    (r + usage.read_bytes, w + usage.written_bytes)
                });
                self.disk_read = (read as f64 / secs) as u64;
                self.disk_write = (write as f64 / secs) as u64;

                let (rx, tx) = self
                    .nets
                    .iter()
                    .filter(|(name, _)| name.as_str() != "lo")
                    .fold((0, 0), |(r, t), (_, n)| {
                        (r + n.received(), t + n.transmitted())
                    });
                self.rx_rate = (rx as f64 / secs) as u64;
                self.tx_rate = (tx as f64 / secs) as u64;

                // Check alert conditions and collect notify tasks
                let now = Instant::now();
                let after = Duration::from_secs(self.config.notify_after_secs.max(1));
                let mut notify_tasks = Vec::new();

                if self.config.notify {
                    // CPU alert
                    let cpu_level =
                        level(self.cpu_pct, self.config.pct_warn, self.config.pct_danger);
                    if alert_step(&mut self.alerts[0], cpu_level, now, after) {
                        notify_tasks.push(notify(format!("CPU at {:.0}%", self.cpu_pct)));
                    }

                    // Memory alert
                    let mem_level =
                        level(self.mem_pct, self.config.pct_warn, self.config.pct_danger);
                    if alert_step(&mut self.alerts[1], mem_level, now, after) {
                        notify_tasks.push(notify(format!("Memory at {:.0}%", self.mem_pct)));
                    }

                    // Disk alert
                    let disk_level =
                        level(self.disk_pct, self.config.pct_warn, self.config.pct_danger);
                    if alert_step(&mut self.alerts[2], disk_level, now, after) {
                        notify_tasks.push(notify(format!("Disk at {:.0}%", self.disk_pct)));
                    }

                    // Temperature alert
                    let temp_level = level(
                        self.temp_max,
                        self.config.temp_warn,
                        self.config.temp_danger,
                    );
                    if alert_step(&mut self.alerts[3], temp_level, now, after) {
                        notify_tasks.push(notify(format!("Temperature at {:.0}°C", self.temp_max)));
                    }

                    if !notify_tasks.is_empty() {
                        return Task::batch(notify_tasks);
                    }
                } else {
                    // Reset alerts if notifications disabled
                    self.alerts = Default::default();
                }
            }
            Message::Config(cfg) => {
                self.config = cfg;
            }
            Message::SetConfig(mut c) => {
                c.pct_danger = c.pct_danger.max(c.pct_warn);
                c.temp_danger = c.temp_danger.max(c.temp_warn);
                c.interval_secs = c.interval_secs.clamp(1, 10);
                if let Some(h) = &self.cfg_handler
                    && let Err(e) = c.write_entry(h)
                {
                    eprintln!("config write failed: {e}");
                }
                self.config = c;
            }
            Message::ToggleSettings => {
                self.show_settings = !self.show_settings;
            }
            Message::OpenMonitor => {
                match std::process::Command::new(&self.config.monitor_cmd).spawn() {
                    Ok(mut child) => {
                        std::thread::spawn(move || {
                            let _ = child.wait();
                        });
                    }
                    Err(e) => eprintln!("failed to launch {}: {e}", self.config.monitor_cmd),
                }
                if let Some(id) = self.popup.take() {
                    return cosmic::task::message(cosmic::Action::Surface(destroy_popup(id)));
                }
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                    self.show_settings = false;
                }
            }
            Message::Surface(a) => {
                return cosmic::task::message(cosmic::Action::Surface(a));
            }
        }
        Task::none()
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Message> {
        let applet = &self.core.applet;

        // Panel metrics
        let cpu_pct_val = format!("{:.0}%", self.cpu_pct);
        let cpu_level = level(self.cpu_pct, self.config.pct_warn, self.config.pct_danger);

        let mem_pct_val = format!("{:.0}%", self.mem_pct);
        let mem_level = level(self.mem_pct, self.config.pct_warn, self.config.pct_danger);

        let disk_pct_val = format!("{:.0}%", self.disk_pct);
        let disk_level = level(self.disk_pct, self.config.pct_warn, self.config.pct_danger);

        let temp_val = format!("{:.0}°C", self.temp_max);
        let temp_level = level(
            self.temp_max,
            self.config.temp_warn,
            self.config.temp_danger,
        );

        // Panel: grouped rows with 4px spacing within, 12px between pairs
        let mut panel_row = widget::row::with_capacity(6);
        let compact = self.config.compact;
        use cosmic::iced::widget::text::Wrapping;
        let pair = |handle: cosmic::widget::icon::Handle,
                    text: String,
                    l: Level|
         -> Element<'_, Message> {
            if compact {
                widget::icon(handle).size(16).class(icon_tint(l)).into()
            } else {
                widget::row![
                    widget::icon(handle).size(16),
                    applet.text(text).class(tint(l)).wrapping(Wrapping::None),
                ]
                .spacing(4)
                .align_y(cosmic::iced::Alignment::Center)
                .into()
            }
        };

        if self.config.show_cpu {
            panel_row = panel_row.push(pair(cpu_icon(), cpu_pct_val, cpu_level));
        }

        if self.config.show_mem {
            panel_row = panel_row.push(pair(mem_icon(), mem_pct_val, mem_level));
        }

        if self.config.show_disk {
            let disk_icon = widget::icon::from_name("drive-harddisk-symbolic").symbolic(true);
            panel_row = panel_row.push(pair(disk_icon.into(), disk_pct_val, disk_level));
        }

        if self.config.show_temp {
            let temp_icon = widget::icon::from_name("temperature-symbolic").symbolic(true);
            panel_row = panel_row.push(pair(temp_icon.into(), temp_val, temp_level));
        }

        if self.config.show_net && !compact {
            let rx_icon = widget::icon::from_name("network-receive-symbolic").symbolic(true);
            panel_row = panel_row.push(pair(rx_icon.into(), fmt_rate(self.rx_rate), Level::Ok));

            let tx_icon = widget::icon::from_name("network-transmit-symbolic").symbolic(true);
            panel_row = panel_row.push(pair(tx_icon.into(), fmt_rate(self.tx_rate), Level::Ok));
        }

        let row_content = panel_row
            .spacing(12)
            .align_y(cosmic::iced::Alignment::Center);

        let have_popup = self.popup;
        let padding = applet.suggested_padding(true).0;
        let btn = widget::button::custom(row_content)
            .class(cosmic::theme::Button::AppletIcon)
            .padding([0, padding])
            .on_press_with_rectangle(move |offset, bounds| {
                if let Some(id) = have_popup {
                    Message::Surface(destroy_popup(id))
                } else {
                    Message::Surface(app_popup::<App>(
                        |_| Default::default(),
                        move |state: &mut App| {
                            let new_id = Id::unique();
                            state.popup = Some(new_id);
                            let mut popup_settings = state.core.applet.get_popup_settings(
                                state.core.main_window_id().unwrap(),
                                new_id,
                                None,
                                None,
                                None,
                            );

                            popup_settings.positioner.anchor_rect = Rectangle {
                                x: (bounds.x - offset.x) as i32,
                                y: (bounds.y - offset.y) as i32,
                                width: bounds.width as i32,
                                height: bounds.height as i32,
                            };

                            popup_settings
                        },
                        Some(Box::new(move |state: &App| {
                            use cosmic::iced::{Length, alignment};

                            if state.show_settings {
                                let cfg = &state.config;
                                let tog =
                                    |title: &'static str, on: bool, f: fn(&mut Config, bool)| {
                                        let c = cfg.clone();
                                        widget::settings::item(
                                            title,
                                            widget::toggler(on).on_toggle(move |v| {
                                                let mut c = c.clone();
                                                f(&mut c, v);
                                                Message::SetConfig(c)
                                            }),
                                        )
                                    };
                                let spin_f =
                                    |title: &'static str, v: f32, f: fn(&mut Config, f32)| {
                                        let c = cfg.clone();
                                        widget::settings::item(
                                            title,
                                            widget::spin_button(
                                                format!("{v:.0}"),
                                                v,
                                                5.0,
                                                0.0,
                                                100.0,
                                                move |n| {
                                                    let mut c = c.clone();
                                                    f(&mut c, n);
                                                    Message::SetConfig(c)
                                                },
                                            ),
                                        )
                                    };
                                let spin_u =
                                    |title: &'static str,
                                     v: u64,
                                     step: u64,
                                     min: u64,
                                     max: u64,
                                     f: fn(&mut Config, u64)| {
                                        let c = cfg.clone();
                                        widget::settings::item(
                                            title,
                                            widget::spin_button(
                                                v.to_string(),
                                                v as f32,
                                                step as f32,
                                                min as f32,
                                                max as f32,
                                                move |n| {
                                                    let mut c = c.clone();
                                                    f(&mut c, n as u64);
                                                    Message::SetConfig(c)
                                                },
                                            ),
                                        )
                                    };
                                let cmd_cfg = cfg.clone();
                                // Header row (always visible)
                                let header = widget::row![
                                    widget::text::heading("Settings"),
                                    widget::space().width(Length::Fill),
                                    widget::button::text("Done").on_press(Message::ToggleSettings),
                                ]
                                .align_y(alignment::Vertical::Center);

                                // Scrollable settings body
                                let settings_body = widget::column![
                                    widget::text::caption("Panel"),
                                    tog("Show CPU", cfg.show_cpu, |c, v| c.show_cpu = v),
                                    tog("Show memory", cfg.show_mem, |c, v| c.show_mem = v),
                                    tog("Show disk", cfg.show_disk, |c, v| c.show_disk = v),
                                    tog("Show temperature", cfg.show_temp, |c, v| c.show_temp = v),
                                    tog("Show network", cfg.show_net, |c, v| c.show_net = v),
                                    tog("Compact (icons only)", cfg.compact, |c, v| c.compact = v),
                                    spin_u("Refresh (s)", cfg.interval_secs, 1, 1, 10, |c, v| c
                                        .interval_secs =
                                        v),
                                    widget::divider::horizontal::light(),
                                    widget::text::caption("Thresholds"),
                                    spin_f("Usage warn %", cfg.pct_warn, |c, v| c.pct_warn = v),
                                    spin_f("Usage danger %", cfg.pct_danger, |c, v| c.pct_danger =
                                        v),
                                    spin_f("Temp warn °C", cfg.temp_warn, |c, v| c.temp_warn = v),
                                    spin_f("Temp danger °C", cfg.temp_danger, |c, v| c
                                        .temp_danger =
                                        v),
                                    widget::divider::horizontal::light(),
                                    widget::text::caption("Alerts"),
                                    tog("Danger notifications", cfg.notify, |c, v| c.notify = v),
                                    spin_u(
                                        "Notify after (s)",
                                        cfg.notify_after_secs,
                                        5,
                                        5,
                                        600,
                                        |c, v| c.notify_after_secs = v
                                    ),
                                    widget::divider::horizontal::light(),
                                    widget::text::caption("System monitor command"),
                                    widget::text_input("cosmic-monitor", &cfg.monitor_cmd)
                                        .on_input(move |s| {
                                            let mut c = cmd_cfg.clone();
                                            c.monitor_cmd = s;
                                            Message::SetConfig(c)
                                        }),
                                ]
                                .spacing(8);

                                let col = widget::column![
                                    header,
                                    widget::container(widget::scrollable(settings_body).spacing(8))
                                        .max_height(480.0),
                                ]
                                .spacing(12)
                                .padding(16);
                                return Element::from(state.core.applet.popup_container(col))
                                    .map(cosmic::Action::App);
                            }

                            let cpu_cores = state
                                .sys
                                .cpus()
                                .iter()
                                .map(|c| c.cpu_usage())
                                .collect::<Vec<_>>();
                            let hot_cores: Vec<(usize, f32)> = cpu_cores
                                .iter()
                                .enumerate()
                                .filter(|(_, pct)| **pct >= state.config.pct_warn)
                                .map(|(i, pct)| (i, *pct))
                                .collect();
                            let hot_count = hot_cores.len();
                            let total_count = cpu_cores.len();
                            let cpu_pct = state.cpu_pct;
                            let cpu_level =
                                level(cpu_pct, state.config.pct_warn, state.config.pct_danger);

                            // CPU section
                            let cpu_header = widget::row![
                                widget::icon(cpu_icon()).size(16),
                                widget::text::heading("CPU"),
                                widget::space().width(Length::Fill),
                                state
                                    .core
                                    .applet
                                    .text(format!("{:.0}%", cpu_pct))
                                    .class(tint(cpu_level)),
                            ]
                            .spacing(8)
                            .align_y(alignment::Vertical::Center);

                            let cpu_bar = bar(cpu_pct, cpu_level);
                            let cpu_caption = widget::text::caption(format!(
                                "{} of {} cores ≥ {:.0}%",
                                hot_count, total_count, state.config.pct_warn
                            ));
                            let la = System::load_average();
                            let load_caption = widget::text::caption(format!(
                                "Load {:.2} {:.2} {:.2}",
                                la.one, la.five, la.fifteen
                            ));

                            // Per-core grid: 4 cores per row, only hot cores
                            let mut cpu_grid_rows: Vec<Element<'_, Message>> = Vec::new();
                            for chunk in hot_cores.chunks(4) {
                                let mut row_items: Vec<Element<'_, Message>> = Vec::new();
                                for (core_idx, pct) in chunk.iter() {
                                    let core_level =
                                        level(*pct, state.config.pct_warn, state.config.pct_danger);
                                    row_items.push(
                                        widget::text::caption(format!("c{} {:.0}%", core_idx, pct))
                                            .class(tint(core_level))
                                            .width(Length::Fixed(72.0))
                                            .into(),
                                    );
                                }
                                cpu_grid_rows.push(widget::row(row_items).spacing(4).into());
                            }

                            let mut cpu_col =
                                widget::column![cpu_header, cpu_bar, cpu_caption, load_caption]
                                    .spacing(4);
                            for row in cpu_grid_rows {
                                cpu_col = cpu_col.push(row);
                            }

                            // Memory section
                            let mem_total = state.sys.total_memory();
                            let mem_used = state.sys.used_memory();
                            let mem_level = level(
                                state.mem_pct,
                                state.config.pct_warn,
                                state.config.pct_danger,
                            );

                            let mem_header = widget::row![
                                widget::icon(mem_icon()).size(16),
                                widget::text::heading("Memory"),
                                widget::space().width(Length::Fill),
                                state
                                    .core
                                    .applet
                                    .text(format!("{:.0}%", state.mem_pct))
                                    .class(tint(mem_level)),
                            ]
                            .spacing(8)
                            .align_y(alignment::Vertical::Center);

                            let mem_bar = bar(state.mem_pct, mem_level);
                            let mem_caption = widget::text::caption(format!(
                                "{} / {}",
                                fmt_gb(mem_used),
                                fmt_gb(mem_total)
                            ));

                            let mut mem_col =
                                widget::column![mem_header, mem_bar, mem_caption].spacing(4);

                            // Add swap info if available
                            let total_swap = state.sys.total_swap();
                            if total_swap > 0 {
                                let used_swap = state.sys.used_swap();
                                mem_col = mem_col.push(widget::text::caption(format!(
                                    "Swap {} / {}",
                                    fmt_gb(used_swap),
                                    fmt_gb(total_swap)
                                )));
                            }

                            // Disk section
                            let mut disk_items: Vec<Element<'_, Message>> = Vec::new();
                            let real = real_disks(&state.disks);
                            for disk in &real {
                                let disk_used = used(disk);
                                let disk_pct =
                                    (disk_used as f64 / disk.total_space() as f64 * 100.0) as f32;
                                let disk_level =
                                    level(disk_pct, state.config.pct_warn, state.config.pct_danger);
                                let mount = disk.mount_point().to_string_lossy().to_string();

                                let disk_header = widget::row![
                                    widget::text::caption(mount).width(Length::Fixed(100.0)),
                                    widget::space().width(Length::Fill),
                                    state
                                        .core
                                        .applet
                                        .text(format!(
                                            "{} / {} · {:.0}%",
                                            fmt_gb(disk_used),
                                            fmt_gb(disk.total_space()),
                                            disk_pct
                                        ))
                                        .class(tint(disk_level))
                                ]
                                .spacing(4);

                                disk_items.push(
                                    widget::column![disk_header, bar(disk_pct, disk_level),]
                                        .spacing(4)
                                        .into(),
                                );
                            }

                            let disk_col = if !disk_items.is_empty() {
                                let mut col = widget::column![
                                    widget::row![
                                        widget::text::heading("Disk"),
                                        widget::space().width(Length::Fill),
                                        widget::text::caption(format!(
                                            "R {}  W {}",
                                            fmt_bytes_rate(state.disk_read),
                                            fmt_bytes_rate(state.disk_write)
                                        )),
                                    ]
                                    .spacing(8)
                                    .align_y(alignment::Vertical::Center)
                                ]
                                .spacing(4);
                                for item in disk_items {
                                    col = col.push(item);
                                }
                                Some(col)
                            } else {
                                None
                            };

                            // Processes section (top 5 by CPU)
                            let mut procs: Vec<_> = state.sys.processes().values().collect();
                            procs.sort_by(|a, b| {
                                b.cpu_usage()
                                    .partial_cmp(&a.cpu_usage())
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            });
                            let ncores = state.sys.cpus().len().max(1) as f32;
                            let mut proc_items: Vec<Element<'_, Message>> = Vec::new();
                            for proc in procs.iter().take(3) {
                                let cpu_pct = proc.cpu_usage() / ncores;
                                let mem_bytes = proc.memory();
                                let proc_row = widget::row![
                                    widget::text::caption(
                                        proc.name().to_string_lossy().to_string()
                                    )
                                    .width(Length::Fill),
                                    widget::text::caption(format!("{:.0}%", cpu_pct))
                                        .width(Length::Fixed(48.0)),
                                    widget::text::caption(fmt_gb(mem_bytes))
                                        .width(Length::Fixed(64.0)),
                                ]
                                .spacing(4);
                                proc_items.push(proc_row.into());
                            }

                            let proc_col = if !proc_items.is_empty() {
                                let mut col =
                                    widget::column![widget::text::heading("Processes")].spacing(4);
                                for item in proc_items {
                                    col = col.push(item);
                                }
                                Some(col)
                            } else {
                                None
                            };

                            // Temperature section: one row per device, max temp per group, top 4
                            use std::collections::HashMap;
                            let mut temp_by_group: HashMap<String, f32> = HashMap::new();
                            for comp in state.comps.iter() {
                                if let Some(t) = comp.temperature() {
                                    let group = sensor_group(comp.label());
                                    temp_by_group
                                        .entry(group)
                                        .and_modify(|max_t| *max_t = max_t.max(t))
                                        .or_insert(t);
                                }
                            }
                            let mut temp_items: Vec<(String, f32)> =
                                temp_by_group.into_iter().collect();
                            temp_items.sort_by(|a, b| {
                                b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
                            });
                            temp_items.truncate(4);

                            let temp_col = if !temp_items.is_empty() {
                                let mut col = widget::column![widget::text::heading("Temperature")]
                                    .spacing(4);
                                for (label, t) in temp_items {
                                    let temp_level =
                                        level(t, state.config.temp_warn, state.config.temp_danger);
                                    let row = widget::row![
                                        widget::text::caption(label).width(Length::Fixed(100.0)),
                                        widget::space().width(Length::Fill),
                                        state
                                            .core
                                            .applet
                                            .text(format!("{:.0}°C", t))
                                            .class(tint(temp_level))
                                    ]
                                    .spacing(4);
                                    col = col.push(row);
                                }
                                Some(col)
                            } else {
                                None
                            };

                            // Network section
                            let net_col = widget::row![
                                widget::icon(
                                    widget::icon::from_name("network-receive-symbolic")
                                        .symbolic(true)
                                        .into()
                                )
                                .size(16),
                                widget::text::body(fmt_rate(state.rx_rate)),
                                widget::icon(
                                    widget::icon::from_name("network-transmit-symbolic")
                                        .symbolic(true)
                                        .into()
                                )
                                .size(16),
                                widget::text::body(fmt_rate(state.tx_rate)),
                            ]
                            .spacing(8)
                            .align_y(alignment::Vertical::Center);

                            // Build scrollable body with sections
                            let mut body = widget::column![cpu_col].spacing(12);

                            body = body.push(widget::divider::horizontal::light());
                            body = body.push(mem_col);

                            if let Some(d_col) = disk_col {
                                body = body.push(widget::divider::horizontal::light());
                                body = body.push(d_col);
                            }

                            if let Some(p_col) = proc_col {
                                body = body.push(widget::divider::horizontal::light());
                                body = body.push(p_col);
                            }

                            if let Some(t_col) = temp_col {
                                body = body.push(widget::divider::horizontal::light());
                                body = body.push(t_col);
                            }

                            body = body.push(widget::divider::horizontal::light());
                            body = body.push(net_col);

                            // Footer row (always visible)
                            let uptime_text = widget::text::caption(format!(
                                "Up {}",
                                fmt_uptime(System::uptime())
                            ));
                            let settings_btn = widget::button::icon(
                                widget::icon::from_name("emblem-system-symbolic").symbolic(true),
                            )
                            .on_press(Message::ToggleSettings);
                            let monitor_btn = widget::button::text("System Monitor")
                                .on_press(Message::OpenMonitor);
                            let footer = widget::row![
                                uptime_text,
                                widget::space().width(Length::Fill),
                                monitor_btn,
                                settings_btn,
                            ]
                            .spacing(8)
                            .align_y(alignment::Vertical::Center);

                            // Popup: scrollable body, pinned footer
                            let popup_col = widget::column![
                                widget::container(widget::scrollable(body).spacing(8))
                                    .max_height(480.0),
                                widget::divider::horizontal::light(),
                                footer,
                            ]
                            .spacing(12)
                            .padding(16);

                            Element::from(state.core.applet.popup_container(popup_col))
                                .map(cosmic::Action::App)
                        })),
                    ))
                }
            });

        applet.autosize_window(btn).into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Message> {
        "".into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

/// Bytes/s to a bits/s string, 1000-based units.
fn fmt_rate(bytes_per_s: u64) -> String {
    let bits = bytes_per_s as f64 * 8.0;
    match bits {
        b if b >= 1e9 => format!("{:.1}Gbps", b / 1e9),
        b if b >= 1e6 => format!("{:.0}Mbps", b / 1e6),
        b if b >= 1e3 => format!("{:.0}Kbps", b / 1e3),
        b => format!("{b:.0}bps"),
    }
}

/// Fires once after `after` of continuous Danger; re-arms only once back to Ok.
#[derive(Default)]
struct Alert {
    since: Option<Instant>,
    fired: bool,
}

fn alert_step(a: &mut Alert, l: Level, now: Instant, after: Duration) -> bool {
    match l {
        Level::Danger => {
            let since = *a.since.get_or_insert(now);
            if !a.fired && now.duration_since(since) >= after {
                a.fired = true;
                return true;
            }
        }
        Level::Warn => a.since = None,
        Level::Ok => *a = Alert::default(),
    }
    false
}

/// Sends a desktop notification over D-Bus; errors are logged, never fatal.
fn notify(summary: String) -> Task<cosmic::Action<Message>> {
    Task::future(async move {
        let res = async {
            let conn = zbus::Connection::session().await?;
            conn.call_method(
                Some("org.freedesktop.Notifications"),
                "/org/freedesktop/Notifications",
                Some("org.freedesktop.Notifications"),
                "Notify",
                &(
                    "COSMIC Monitor",
                    0u32,
                    "dialog-warning-symbolic",
                    summary.as_str(),
                    "",
                    Vec::<&str>::new(),
                    std::collections::HashMap::<&str, zbus::Variant>::new(),
                    -1i32,
                ),
            )
            .await?;
            zbus::Result::Ok(())
        }
        .await;
        if let Err(e) = res {
            eprintln!("notification failed: {e}");
        }
    })
    .discard()
}

#[cfg(test)]
#[test]
fn alert_step_test() {
    let mut a = Alert::default();
    let t0 = Instant::now();
    let after = Duration::from_secs(30);

    // Danger at t0 → false
    assert!(!alert_step(&mut a, Level::Danger, t0, after));

    // Danger at t0+29s → false
    assert!(!alert_step(
        &mut a,
        Level::Danger,
        t0 + Duration::from_secs(29),
        after
    ));

    // Danger at t0+30s → true (fires)
    assert!(alert_step(
        &mut a,
        Level::Danger,
        t0 + Duration::from_secs(30),
        after
    ));

    // Danger at t0+60s → false (already fired)
    assert!(!alert_step(
        &mut a,
        Level::Danger,
        t0 + Duration::from_secs(60),
        after
    ));

    // Warn at t0+61s → false
    assert!(!alert_step(
        &mut a,
        Level::Warn,
        t0 + Duration::from_secs(61),
        after
    ));

    // Danger at t0+62s → false (still fired)
    assert!(!alert_step(
        &mut a,
        Level::Danger,
        t0 + Duration::from_secs(62),
        after
    ));

    // Danger at t0+100s → false (still fired)
    assert!(!alert_step(
        &mut a,
        Level::Danger,
        t0 + Duration::from_secs(100),
        after
    ));

    // Ok at t0+101s → false (re-arms)
    assert!(!alert_step(
        &mut a,
        Level::Ok,
        t0 + Duration::from_secs(101),
        after
    ));

    // Danger at t0+102s → false (since reset)
    assert!(!alert_step(
        &mut a,
        Level::Danger,
        t0 + Duration::from_secs(102),
        after
    ));

    // Danger at t0+132s → true (fires again after re-arm)
    assert!(alert_step(
        &mut a,
        Level::Danger,
        t0 + Duration::from_secs(132),
        after
    ));
}

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<App>(())
}

#[cfg(test)]
#[test]
fn fmt_rate_units() {
    assert_eq!(fmt_rate(0), "0bps");
    assert_eq!(fmt_rate(100), "800bps");
    assert_eq!(fmt_rate(1_500), "12Kbps");
    assert_eq!(fmt_rate(15_000_000), "120Mbps");
    assert_eq!(fmt_rate(250_000_000), "2.0Gbps");
}

#[cfg(test)]
#[test]
fn fmt_bytes_rate_units() {
    assert_eq!(fmt_bytes_rate(0), "0 B/s");
    assert_eq!(fmt_bytes_rate(500), "500 B/s");
    assert_eq!(fmt_bytes_rate(1_500), "2 KB/s");
    assert_eq!(fmt_bytes_rate(15_000_000), "15.0 MB/s");
    assert_eq!(fmt_bytes_rate(250_000_000), "250.0 MB/s");
    assert_eq!(fmt_bytes_rate(1_500_000_000), "1.5 GB/s");
}

#[cfg(test)]
#[test]
fn is_real_fs_test() {
    assert!(is_real_fs("ext4", "/"));
    assert!(is_real_fs("btrfs", "/home"));
    assert!(!is_real_fs("tmpfs", "/tmp"));
    assert!(!is_real_fs("vfat", "/boot/efi"));
    assert!(!is_real_fs("squashfs", "/snap/core/1"));
    assert!(!is_real_fs("ext4", "/run/media/x"));
}

#[cfg(test)]
#[test]
fn fmt_uptime_test() {
    assert_eq!(fmt_uptime(0), "0m");
    assert_eq!(fmt_uptime(59), "0m");
    assert_eq!(fmt_uptime(3600), "1h 0m");
    assert_eq!(fmt_uptime(90061), "1d 1h");
}

#[cfg(test)]
#[test]
fn level_boundaries() {
    assert_eq!(level(69.9, 70.0, 90.0), Level::Ok);
    assert_eq!(level(70.0, 70.0, 90.0), Level::Warn);
    assert_eq!(level(89.9, 70.0, 90.0), Level::Warn);
    assert_eq!(level(90.0, 70.0, 90.0), Level::Danger);
    assert_eq!(level(69.9, 70.0, 85.0), Level::Ok);
    assert_eq!(level(70.0, 70.0, 85.0), Level::Warn);
    assert_eq!(level(85.0, 70.0, 85.0), Level::Danger);
}

#[cfg(test)]
#[test]
fn fmt_gb_test() {
    assert_eq!(fmt_gb(4_200_000_000), "4.2 GB");
    assert_eq!(fmt_gb(1_000_000_000), "1.0 GB");
    assert_eq!(fmt_gb(16_000_000_000), "16.0 GB");
}

#[cfg(test)]
#[test]
fn sensor_group_test() {
    assert_eq!(sensor_group("coretemp Core 0"), "CPU");
    assert_eq!(sensor_group("coretemp Package id 0"), "CPU");
    assert_eq!(sensor_group("nvme Composite Samsung SSD"), "NVMe");
    assert_eq!(sensor_group("iwlwifi_1 temp1"), "Wi-Fi");
    assert_eq!(sensor_group("BAT1 temp1"), "Battery");
    assert_eq!(
        sensor_group("ucsi_source_psy_USBC000:001 temp1"),
        "ucsi_source_psy_USBC000:001"
    );
    assert_eq!(sensor_group(""), "");
}
