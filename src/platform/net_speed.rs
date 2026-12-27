//! Read cumulative octets for one uplink. The owner drops the worker when hidden.
use super::{
    window::WM_NET_SPEED,
    worker::{Board, Wake, Worker},
};
use crate::core::{
    events::WindowId,
    net_state::{Live, Meter, Sample},
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use windows::Win32::NetworkManagement::{
    IpHelper::{
        FreeMibTable, GetIfTable2, IF_TYPE_IEEE80211, IF_TYPE_SOFTWARE_LOOPBACK, IF_TYPE_TUNNEL,
        MIB_IF_TABLE2,
    },
    Ndis::IfOperStatusUp,
};

struct Table(*mut MIB_IF_TABLE2);
impl Drop for Table {
    fn drop(&mut self) {
        // SAFETY: owned non-null table returned by GetIfTable2.
        unsafe {
            FreeMibTable(self.0.cast());
        }
    }
}

/// Prefer the active hardware interface. If a VPN owns the default profile,
/// choose one hardware path, falling back to the profile itself only if necessary.
fn candidate(id: u128, uplink: u128, flags: u8, kind: u32) -> Option<(bool, bool)> {
    // InterfaceAndOperStatusFlags packs HardwareInterface and FilterInterface
    // in the low two bits, respectively.
    if flags & 2 != 0 || matches!(kind, IF_TYPE_SOFTWARE_LOOPBACK | IF_TYPE_TUNNEL) {
        return None;
    }
    let physical = flags & 1 != 0;
    (physical || id == uplink).then_some((physical, id == uplink))
}

fn sample(uplink: u128) -> Option<Sample> {
    let mut ptr = std::ptr::null_mut();
    // SAFETY: on success Windows supplies NumEntries contiguous rows. The allocation
    // stays alive until the copied result has been selected.
    let mut best = None;
    unsafe {
        GetIfTable2(&mut ptr).ok().ok()?;
        if ptr.is_null() {
            return None;
        }
        let table = Table(ptr);
        let rows: &[windows::Win32::NetworkManagement::IpHelper::MIB_IF_ROW2] =
            std::slice::from_raw_parts(
                std::ptr::addr_of!((*table.0).Table).cast(),
                (*table.0).NumEntries as usize,
            );
        for r in rows {
            let flags = r.InterfaceAndOperStatusFlags._bitfield;
            if r.OperStatus != IfOperStatusUp {
                continue;
            }
            let id = r.InterfaceGuid.to_u128();
            let Some(priority) = candidate(id, uplink, flags, r.Type) else {
                continue;
            };
            let rank = (priority, r.InOctets.saturating_add(r.OutOctets));
            if best.is_none_or(|(old, _)| rank > old) {
                let link = [r.ReceiveLinkSpeed, r.TransmitLinkSpeed]
                    .into_iter()
                    .find(|&v| v != 0 && v != u64::MAX)
                    .unwrap_or_default();
                best = Some((
                    rank,
                    Sample {
                        id,
                        rx: r.InOctets,
                        tx: r.OutOctets,
                        link,
                        wifi: r.Type == IF_TYPE_IEEE80211,
                    },
                ));
            }
        }
    }
    best.map(|(_, sample)| sample)
}

pub struct Monitor {
    pub uplink: u128,
    _worker: Worker<()>,
    board: Arc<Board<Live>>,
}

impl Monitor {
    pub fn start(window: WindowId, uplink: u128) -> Self {
        let board = Arc::new(Board::new(Live::default(), Some(window)).with_message(WM_NET_SPEED));
        let out = board.clone();
        let worker = Worker::start("net-speed", move |requests| {
            let mut meter = Meter::default();
            let mut last = Instant::now();
            loop {
                let now = Instant::now();
                if let Some(sample) = sample(uplink) {
                    meter.push(sample, now - last);
                } else {
                    meter = Meter::default();
                }
                last = now;
                out.write(|v| *v = meter.live);
                if requests.next_until(Some(now + Duration::from_secs(1))) == Wake::End {
                    break;
                }
            }
        });
        Self {
            uplink,
            _worker: worker,
            board,
        }
    }
    pub fn read(&self) -> Live {
        self.board.read()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefer_the_uplink_without_stacking_filters_or_virtual_devices() {
        let rank = |id, flags, kind| candidate(id, 7, flags, kind);
        for kind in [IF_TYPE_TUNNEL, IF_TYPE_SOFTWARE_LOOPBACK] {
            assert!(rank(7, 1, kind).is_none());
        }
        assert!(rank(7, 3, IF_TYPE_IEEE80211).is_none());
        assert!(rank(8, 0, IF_TYPE_IEEE80211).is_none());
        let wireless = |id, flags| rank(id, flags, IF_TYPE_IEEE80211);
        assert!(wireless(7, 0).is_some());
        assert!(wireless(7, 1) > wireless(8, 1));
        assert!(wireless(8, 1) > wireless(7, 0));
    }
}
