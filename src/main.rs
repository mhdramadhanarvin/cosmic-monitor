use std::time::{Duration, Instant};

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Subscription, time};
use cosmic::prelude::*;
use sysinfo::{Networks, System};

struct App {
    core: cosmic::Core,
    sys: System,
    nets: Networks,
    last: Instant,
    label: String,
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    Noop,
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
        let app = App {
            core,
            sys,
            nets: Networks::new_with_refreshed_list(),
            last: Instant::now(),
            label: "CPU --% Mem --%".into(),
        };
        (app, Task::none())
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_secs(1)).map(|_| Message::Tick)
    }

    fn update(&mut self, message: Message) -> Task<cosmic::Action<Message>> {
        if let Message::Tick = message {
            self.sys.refresh_cpu_usage();
            self.sys.refresh_memory();
            // true = drop interfaces that disappeared (VPN down, USB tether unplugged)
            self.nets.refresh(true);
            let secs = self.last.elapsed().as_secs_f64().max(0.001);
            self.last = Instant::now();

            let (rx, tx) = self
                .nets
                .iter()
                .filter(|(name, _)| name.as_str() != "lo")
                .fold((0, 0), |(r, t), (_, n)| (r + n.received(), t + n.transmitted()));
            let mem = self.sys.used_memory() as f64 / self.sys.total_memory().max(1) as f64;

            self.label = format!(
                "CPU {:.0}%  Mem {:.0}%  ↓{} ↑{}",
                self.sys.global_cpu_usage(),
                mem * 100.0,
                fmt_rate((rx as f64 / secs) as u64),
                fmt_rate((tx as f64 / secs) as u64),
            );
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let applet = &self.core.applet;
        // autosize lets the panel grow the applet window to the label width;
        // without it the label wraps word-per-line inside an icon-sized square.
        let label = applet.text(&self.label).wrapping(Wrapping::None);
        applet.autosize_window(applet.text_button(label, Message::Noop)).into()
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
