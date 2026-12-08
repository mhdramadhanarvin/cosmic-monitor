// SPDX-License-Identifier: GPL-3.0-only

use std::time::{Duration, Instant};

use cosmic::iced::window::Id;
use cosmic::iced::{Rectangle, Subscription, time};
use cosmic::prelude::*;
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::widget;
use sysinfo::{Components, Disks, Networks, System};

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
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    PopupClosed(Id),
    Surface(cosmic::surface::Action<Message>),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Level {
    Ok,
    Warn,
    Danger,
}

const PCT_WARN: f32 = 70.0;
const PCT_DANGER: f32 = 90.0;
const TEMP_WARN: f32 = 70.0;
const TEMP_DANGER: f32 = 85.0;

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
        };
        (app, Task::none())
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_secs(1)).map(|_| Message::Tick)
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
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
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
        let cpu_level = level(self.cpu_pct, PCT_WARN, PCT_DANGER);

        let mem_pct_val = format!("{:.0}%", self.mem_pct);
        let mem_level = level(self.mem_pct, PCT_WARN, PCT_DANGER);

        let disk_pct_val = format!("{:.0}%", self.disk_pct);
        let disk_level = level(self.disk_pct, PCT_WARN, PCT_DANGER);

        let temp_val = format!("{:.0}°C", self.temp_max);
        let temp_level = level(self.temp_max, TEMP_WARN, TEMP_DANGER);

        // Panel: grouped rows with 4px spacing within, 12px between pairs
        let cpu_row = widget::row![
            widget::icon(cpu_icon()).size(16),
            applet
                .text(cpu_pct_val)
                .class(tint(cpu_level))
                .wrapping(cosmic::iced::widget::text::Wrapping::None),
        ]
        .spacing(4)
        .align_y(cosmic::iced::Alignment::Center);

        let mem_row = widget::row![
            widget::icon(mem_icon()).size(16),
            applet
                .text(mem_pct_val)
                .class(tint(mem_level))
                .wrapping(cosmic::iced::widget::text::Wrapping::None),
        ]
        .spacing(4)
        .align_y(cosmic::iced::Alignment::Center);

        let disk_icon = widget::icon::from_name("drive-harddisk-symbolic").symbolic(true);
        let disk_row = widget::row![
            widget::icon(disk_icon.into()).size(16),
            applet
                .text(disk_pct_val)
                .class(tint(disk_level))
                .wrapping(cosmic::iced::widget::text::Wrapping::None),
        ]
        .spacing(4)
        .align_y(cosmic::iced::Alignment::Center);

        let temp_icon = widget::icon::from_name("temperature-symbolic").symbolic(true);
        let temp_row = widget::row![
            widget::icon(temp_icon.into()).size(16),
            applet
                .text(temp_val)
                .class(tint(temp_level))
                .wrapping(cosmic::iced::widget::text::Wrapping::None),
        ]
        .spacing(4)
        .align_y(cosmic::iced::Alignment::Center);

        let rx_icon = widget::icon::from_name("network-receive-symbolic").symbolic(true);
        let rx_row = widget::row![
            widget::icon(rx_icon.into()).size(16),
            applet
                .text(fmt_rate(self.rx_rate))
                .wrapping(cosmic::iced::widget::text::Wrapping::None),
        ]
        .spacing(4)
        .align_y(cosmic::iced::Alignment::Center);

        let tx_icon = widget::icon::from_name("network-transmit-symbolic").symbolic(true);
        let tx_row = widget::row![
            widget::icon(tx_icon.into()).size(16),
            applet
                .text(fmt_rate(self.tx_rate))
                .wrapping(cosmic::iced::widget::text::Wrapping::None),
        ]
        .spacing(4)
        .align_y(cosmic::iced::Alignment::Center);

        let row_content = widget::row![cpu_row, mem_row, disk_row, temp_row, rx_row, tx_row,]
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

                            let cpu_cores = state
                                .sys
                                .cpus()
                                .iter()
                                .map(|c| c.cpu_usage())
                                .collect::<Vec<_>>();
                            let high_core_count =
                                cpu_cores.iter().filter(|&&pct| pct >= 80.0).count();
                            let cpu_pct = state.cpu_pct;
                            let cpu_level = level(cpu_pct, PCT_WARN, PCT_DANGER);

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
                                "{} of {} cores ≥ 80%",
                                high_core_count,
                                cpu_cores.len()
                            ));
                            let la = System::load_average();
                            let load_caption = widget::text::caption(format!(
                                "Load {:.2} {:.2} {:.2}",
                                la.one, la.five, la.fifteen
                            ));

                            // Per-core grid: 4 cores per row
                            let mut cpu_grid_rows: Vec<Element<'_, Message>> = Vec::new();
                            for chunk in cpu_cores.chunks(4) {
                                let mut row_items: Vec<Element<'_, Message>> = Vec::new();
                                for (i, &pct) in chunk.iter().enumerate() {
                                    let core_idx = (cpu_grid_rows.len() * 4) + i;
                                    let core_level = level(pct, PCT_WARN, PCT_DANGER);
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
                            let mem_level = level(state.mem_pct, PCT_WARN, PCT_DANGER);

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
                                let disk_level = level(disk_pct, PCT_WARN, PCT_DANGER);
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
                            for proc in procs.iter().take(5) {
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

                            // Temperature section
                            let mut temp_items = Vec::new();
                            for comp in state.comps.iter() {
                                if let Some(t) = comp.temperature() {
                                    let temp_level = level(t, TEMP_WARN, TEMP_DANGER);
                                    temp_items.push((comp.label().to_string(), t, temp_level));
                                }
                            }

                            let temp_col = if !temp_items.is_empty() {
                                let mut col = widget::column![widget::text::heading("Temperature")]
                                    .spacing(4);
                                for (label, t, temp_level) in temp_items {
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

                            // Assemble popup
                            let mut popup_col = widget::column![cpu_col].spacing(12).padding(16);

                            popup_col = popup_col.push(widget::divider::horizontal::light());
                            popup_col = popup_col.push(mem_col);

                            if let Some(d_col) = disk_col {
                                popup_col = popup_col.push(widget::divider::horizontal::light());
                                popup_col = popup_col.push(d_col);
                            }

                            if let Some(p_col) = proc_col {
                                popup_col = popup_col.push(widget::divider::horizontal::light());
                                popup_col = popup_col.push(p_col);
                            }

                            if let Some(t_col) = temp_col {
                                popup_col = popup_col.push(widget::divider::horizontal::light());
                                popup_col = popup_col.push(t_col);
                            }

                            popup_col = popup_col.push(widget::divider::horizontal::light());
                            popup_col = popup_col.push(net_col);

                            popup_col = popup_col.push(widget::divider::horizontal::light());
                            popup_col = popup_col.push(widget::text::caption(format!(
                                "Up {}",
                                fmt_uptime(System::uptime())
                            )));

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
