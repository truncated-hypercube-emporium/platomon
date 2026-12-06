//! Background collector thread. Samples this machine at `poll_hz` in
//! platomon's own process (through `platomon-driver`) and publishes the
//! latest immutable [`RawMetrics`] snapshot.

mod local;

pub use platomon_proto::metrics::{IoSample, RawMetrics, SensorSample};
pub use platomon_proto::wire;
use platomon_proto::{Catalog, Snapshot};

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

type Shared = Arc<Mutex<Option<RawMetrics>>>;
type Stop = Arc<AtomicBool>;

/// Where the metrics come from, or why there are none.
type Source = Arc<Mutex<Result<String, String>>>;

/// Sampling more often than this gives no new CPU readings.
const MIN_INTERVAL: Duration = Duration::from_millis(200);

pub struct Collector {
    shared: Shared,
    stop: Stop,
    handle: Option<JoinHandle<()>>,
    source: Source,
}

impl Collector {
    /// Sample this machine on a background thread.
    pub fn spawn(poll_hz: f32) -> Self {
        let shared: Shared = Arc::default();
        let stop: Stop = Arc::default();
        let source: Source = Arc::new(Mutex::new(Ok("starting".into())));
        let interval = Duration::from_secs_f32(1.0 / poll_hz.clamp(0.5, 20.0)).max(MIN_INTERVAL);

        let (s, st, so) = (shared.clone(), stop.clone(), source.clone());
        let handle = thread::Builder::new()
            .name("platomon-collector".into())
            .spawn(move || local::run(s, st, so, interval))
            .ok();

        Self { shared, stop, handle, source }
    }

    /// Latest snapshot, if any has been published yet.
    pub fn latest(&self) -> Option<RawMetrics> {
        self.shared.lock().ok().and_then(|g| g.clone())
    }

    /// Where the metrics come from, or why there are none.
    pub fn source(&self) -> Result<String, String> {
        self.source.lock().map_or_else(|_| Err("the collector stopped".into()), |s| s.clone())
    }

    /// For the stats bar: that there are no metrics (`""`: there are).
    pub fn warning(&self) -> &'static str {
        if self.source().is_err() { " | no metrics" } else { "" }
    }
}

impl Drop for Collector {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            h.thread().unpark();
            let _ = h.join();
        }
    }
}

/// One look at everything there is, for `--list sensors`: where the
/// readings come from, the devices and sources, and a sample.
pub fn probe() -> Result<(String, Catalog, Snapshot), String> {
    local::probe()
}
