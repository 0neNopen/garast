//! One active interface, decimal SI units. All speeds are bits per second internally.
use crate::config::{Config, NetStyle, NetUnit};
use std::time::Duration;

pub fn width(config: &Config) -> Option<f32> {
    if !config.show_dock_net_speed
        || !config
            .dock_layout
            .contains(&crate::core::dock_layout_config::DockModuleToken::NetSpeed)
    {
        return None;
    }
    match config.net_speed_style {
        NetStyle::Stacked => Some(64.),
        NetStyle::Compact => Some(50.),
        NetStyle::PopoverOnly => None,
    }
}

pub fn wanted(awake: bool, connected: bool, visible_badge: bool, panel: bool) -> bool {
    awake && connected && (visible_badge || panel)
}

pub fn rate(bps: u64, unit: NetUnit, compact: bool) -> String {
    let mut n = bps as f64;
    let suffix = match unit {
        NetUnit::Bytes => {
            n /= 8.;
            ["B/s", "KB/s", "MB/s", "GB/s", "TB/s"]
        }
        NetUnit::Bits => ["bps", "Kbps", "Mbps", "Gbps", "Tbps"],
    };
    let mut i = 0;
    while n >= 999.5 && i < suffix.len() - 1 {
        n /= 1000.;
        i += 1;
    }
    let value = if i > 0 && n < 9.95 {
        format!("{n:.1}")
    } else {
        format!("{:.0}", n.min(999.))
    };
    if compact {
        format!("{value}{}", &suffix[i][..1])
    } else {
        format!("{value} {}", suffix[i])
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Badge {
    pub style: NetStyle,
    pub unit: NetUnit,
    pub down: u64,
    pub up: u64,
    pub dim: bool,
}

impl Badge {
    pub fn new(config: &Config, speed: &Live) -> Option<Self> {
        width(config)?;
        Some(Self {
            style: config.net_speed_style,
            unit: config.net_speed_unit,
            down: speed.down,
            up: speed.up,
            dim: config.net_speed_dim_idle && speed.down.saturating_add(speed.up) < 8000,
        })
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    pub id: u128,
    pub rx: u64,
    pub tx: u64,
    pub link: u64,
    pub wifi: bool,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Live {
    pub down: u64,
    pub up: u64,
    pub link: u64,
    pub wifi: bool,
    samples: [u64; 30],
    next: usize,
}

impl Live {
    pub fn history(&self) -> impl Iterator<Item = u64> + '_ {
        self.samples[self.next..]
            .iter()
            .chain(&self.samples[..self.next])
            .copied()
    }
}

#[derive(Default)]
pub struct Meter {
    previous: Option<Sample>,
    pub live: Live,
}
impl Meter {
    pub fn push(&mut self, new: Sample, dt: Duration) {
        let old = self.previous.replace(new);
        if old.is_none_or(|s| s.id != new.id) || dt > Duration::from_secs(5) || dt.is_zero() {
            self.live = Live {
                link: new.link,
                wifi: new.wifi,
                ..Live::default()
            };
            return;
        }
        let old = old.unwrap();
        let speed = |a: u64, b| (a.saturating_sub(b) as f64 * 8. / dt.as_secs_f64()).round() as u64;
        let live = &mut self.live;
        live.down = speed(new.rx, old.rx);
        live.up = speed(new.tx, old.tx);
        live.link = new.link;
        let total = live.down.saturating_add(live.up);
        // Advancing an entirely flat ring would otherwise wake the UI at 1 Hz.
        if live.samples.iter().all(|v| *v == total) {
            return;
        }
        live.samples[live.next] = total;
        live.next = (live.next + 1) % live.samples.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{NetStyle::*, NetUnit::*};
    #[test]
    fn zero_traffic_does_not_wake_the_ui_or_toggle_idle_ink() {
        let mut meter = Meter::default();
        let mut sample = Sample {
            link: 100_000_000,
            ..Default::default()
        };
        let tick = Duration::from_secs(1);
        meter.push(sample, tick);
        let baseline = meter.live;
        meter.push(sample, tick);
        assert_eq!(meter.live, baseline);
        let dim = |v: &Live| Badge::new(&Config::default(), v).unwrap().dim;
        assert!(dim(&baseline));
        sample.tx = 1000;
        meter.push(sample, tick);
        assert!(!dim(&meter.live));
    }

    #[test]
    fn rates_fit_four_digits_in_both_units() {
        for (bps, unit, expected) in [
            (336, Bytes, "42 B/s"),
            (336000, Bytes, "42 KB/s"),
            (9600000, Bytes, "1.2 MB/s"),
            (42000, Bits, "42 Kbps"),
            (144000000, Bits, "144 Mbps"),
        ] {
            assert_eq!(rate(bps, unit, false), expected);
        }
        for n in [0, 999, 9999, 99999, 999999, 9999999, 999999999, u64::MAX] {
            for unit in [Bytes, Bits] {
                assert!(rate(n, unit, true).len() <= 5);
                assert!(rate(n, unit, false).len() <= 9);
            }
        }
    }
    #[test]
    fn stale_or_reset_counters_never_become_a_burst() {
        let mut meter = Meter::default();
        let mut sample = Sample {
            id: 1,
            rx: 100,
            tx: 10,
            link: 1000000,
            ..Default::default()
        };
        let sec = Duration::from_secs(1);
        meter.push(sample, sec);
        sample.rx += 100;
        sample.tx += 200;
        meter.push(sample, sec);
        assert_eq!((meter.live.down, meter.live.up), (800, 1600));
        for (id, rx, dt) in [
            (1, 2, sec),
            (1, 5000000, sec * 6),
            (2, u64::MAX, sec),
            (2, 2, sec),
            (2, 100, Duration::ZERO),
        ] {
            sample.id = id;
            sample.rx = rx;
            meter.push(sample, dt);
            assert_eq!(meter.live.down, 0);
        }
        for n in 1..=31 {
            sample.rx += n;
            meter.push(sample, sec);
        }
        assert_eq!(
            meter.live.history().collect::<Vec<_>>(),
            (2..=31).map(|n| n * 8).collect::<Vec<_>>()
        );
    }
    #[test]
    fn only_visible_consumers_sample_online() {
        assert!(wanted(true, true, true, false));
        assert!(wanted(true, true, false, true));
        assert!(!wanted(false, true, true, true));
        assert!(!wanted(true, false, true, true));
        assert!(!wanted(true, true, false, false));
    }
    #[test]
    fn style_and_units_round_trip_and_width_is_independent_of_rates() {
        for style in [Stacked, Compact, PopoverOnly] {
            for unit in [Bytes, Bits] {
                let config = Config {
                    net_speed_unit: unit,
                    net_speed_style: style,
                    net_speed_dim_idle: false,
                    ..Config::default()
                };
                let text = config
                    .entries()
                    .iter()
                    .map(|(k, v)| format!("{k} = {v}\n"))
                    .collect::<String>();
                assert_eq!(Config::parse(&text).unwrap(), config);
                assert_eq!(
                    width(&config),
                    match style {
                        Stacked => Some(64.),
                        Compact => Some(50.),
                        PopoverOnly => None,
                    }
                );
            }
        }
        let hidden = Config::parse("dock_layout=['clock','apps']").unwrap();
        assert_eq!(
            width(&hidden),
            None,
            "an omitted badge must not start the sampler"
        );
        assert_eq!(
            width(&Config {
                show_dock_net_speed: false,
                ..Config::default()
            }),
            None
        );
    }
}
