//! Background native inventory refresh. No GUI timers, shell commands, or
//! authentication requests: discovery only reads device metadata.
// Hardened module: no unchecked indexing or arithmetic in shipped code (CWE-125, CWE-190).
#![cfg_attr(
    not(test),
    deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)
)]
use super::Drive;
use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TryRecvError, TrySendError},
    time::{Duration, Instant},
};
type Inventory = Result<Vec<Drive>, String>;

#[derive(Debug)]
pub struct InventoryUpdate {
    pub started_at: Instant,
    pub inventory: Inventory,
}

/// The drive monitor's worker thread has ended.
#[derive(Debug)]
pub struct Stopped;

pub struct DriveMonitor {
    updates: Receiver<InventoryUpdate>,
    refresh: SyncSender<()>,
}
impl DriveMonitor {
    pub fn request_refresh(&self) -> bool {
        match self.refresh.try_send(()) {
            Ok(()) | Err(TrySendError::Full(())) => true,
            Err(TrySendError::Disconnected(())) => false,
        }
    }
    /// The newest inventory, or `Err(Stopped)` once the worker is gone and
    /// nothing is left to read, so a refresh waiting on it can be given up.
    pub fn take_update(&mut self) -> Result<Option<InventoryUpdate>, Stopped> {
        let mut latest = None;
        loop {
            match self.updates.try_recv() {
                Ok(update) => latest = Some(update),
                Err(TryRecvError::Empty) => return Ok(latest),
                Err(TryRecvError::Disconnected) if latest.is_some() => return Ok(latest),
                Err(TryRecvError::Disconnected) => return Err(Stopped),
            }
        }
    }
}

pub fn watch() -> Option<DriveMonitor> {
    if !super::AVAILABLE {
        return None;
    }
    watch_with(Duration::from_secs(2), super::discover)
}

fn watch_with(
    interval: Duration,
    mut discover: impl FnMut() -> Inventory + Send + 'static,
) -> Option<DriveMonitor> {
    // Bounded mailboxes coalesce bursts and preserve the newest snapshot on the
    // next check if the UI was occupied by a native file dialog.
    let (updates, receiver) = mpsc::sync_channel(1);
    let (refresh, requests) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("drive-monitor".into())
        .spawn(move || {
            let mut previous = None;
            let mut force = true;
            loop {
                let started_at = Instant::now();
                let current = discover();
                if force || previous.as_ref() != Some(&current) {
                    let update = InventoryUpdate {
                        started_at,
                        inventory: current.clone(),
                    };
                    // A requested refresh must be delivered even if an automatic
                    // snapshot is already waiting for the UI.
                    let sent = if force {
                        updates
                            .send(update)
                            .map_err(|err| TrySendError::Disconnected(err.0))
                    } else {
                        updates.try_send(update)
                    };
                    match sent {
                        Ok(()) => {
                            previous = Some(current);
                        }
                        Err(TrySendError::Full(_)) => {} // Keep previous; retry the newest state next time.
                        Err(TrySendError::Disconnected(_)) => break,
                    }
                }
                match requests.recv_timeout(interval) {
                    Ok(()) => force = true,
                    Err(RecvTimeoutError::Timeout) => force = false,
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        })
        .ok()?;
    // Dropping the monitor disconnects requests, wakes the worker, and releases
    // its context/connection resources instead of leaving a permanent thread.
    Some(DriveMonitor {
        updates: receiver,
        refresh,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    fn drive(name: &str) -> Drive {
        Drive {
            path: format!("/dev/{name}").into(),
            name: name.into(),
            name_is_message: false,
            size: 1024,
            kind: "USB drive".into(),
            location: "Not mounted".into(),
            mounted: false,
            encrypted: false,
            sector_size: 512,
            phone: false,
            unlocked: false,
            parent: None,
            system: false,
        }
    }
    #[test]
    fn monitor_reports_plug_unplug_and_manual_refresh_without_unchanged_updates() {
        let state = Arc::new(Mutex::new(Ok(vec![drive("one")])));
        let worker_state = Arc::clone(&state);
        let monitor = watch_with(Duration::from_millis(10), move || {
            worker_state.lock().unwrap().clone()
        })
        .unwrap();
        assert_eq!(
            monitor
                .updates
                .recv_timeout(Duration::from_secs(1))
                .unwrap()
                .inventory
                .unwrap()
                .len(),
            1
        );
        monitor
            .updates
            .recv_timeout(Duration::from_millis(40))
            .unwrap_err();
        *state.lock().unwrap() = Ok(vec![drive("one"), drive("two")]);
        assert_eq!(
            monitor
                .updates
                .recv_timeout(Duration::from_secs(1))
                .unwrap()
                .inventory
                .unwrap()
                .len(),
            2
        );
        *state.lock().unwrap() = Ok(vec![drive("two")]);
        assert_eq!(
            monitor
                .updates
                .recv_timeout(Duration::from_secs(1))
                .unwrap()
                .inventory
                .unwrap()[0]
                .name,
            "two"
        );
        assert!(monitor.request_refresh());
        assert_eq!(
            monitor
                .updates
                .recv_timeout(Duration::from_secs(1))
                .unwrap()
                .inventory
                .unwrap()
                .len(),
            1
        );
        *state.lock().unwrap() = Err("temporary discovery error".into());
        monitor
            .updates
            .recv_timeout(Duration::from_secs(1))
            .unwrap()
            .inventory
            .unwrap_err();
        *state.lock().unwrap() = Ok(vec![drive("two")]);
        monitor
            .updates
            .recv_timeout(Duration::from_secs(1))
            .unwrap()
            .inventory
            .unwrap();
    }
    #[test]
    fn manual_refresh_delivers_a_fresh_result_behind_an_older_snapshot() {
        let (started, starts) = mpsc::channel();
        let monitor = watch_with(Duration::from_secs(60), move || {
            started.send(()).unwrap();
            Ok(vec![drive("one")])
        })
        .unwrap();

        starts.recv_timeout(Duration::from_secs(1)).unwrap();
        let requested_at = Instant::now();
        assert!(monitor.request_refresh());
        starts.recv_timeout(Duration::from_secs(1)).unwrap();

        let older = monitor
            .updates
            .recv_timeout(Duration::from_secs(1))
            .unwrap();
        let fresh = monitor
            .updates
            .recv_timeout(Duration::from_secs(1))
            .unwrap();
        assert!(older.started_at <= requested_at);
        assert!(fresh.started_at >= requested_at);
        assert_eq!(fresh.inventory, older.inventory);
    }

    #[test]
    fn a_worker_that_dies_is_reported_instead_of_leaving_a_refresh_waiting() {
        let mut monitor =
            watch_with(Duration::from_millis(10), || panic!("discovery crashed")).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while matches!(monitor.take_update(), Ok(None)) {
            assert!(Instant::now() < deadline, "stop was never seen");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(matches!(monitor.take_update(), Err(Stopped)));
    }
}
