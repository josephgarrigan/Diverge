//! Per-agent item broadcast bus, active-call/hold tracking, and idle checks.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::broadcast;

use crate::item::Item;

const CAPACITY: usize = 256;

struct Bus {
    tx: broadcast::Sender<Item>,
    open_run: Option<u64>,
    holds: usize,
    active_calls: usize,
    busy_turns: usize,
    last_activity: Instant,
}

impl Bus {
    fn new() -> Self {
        let (tx, _) = broadcast::channel(CAPACITY);
        Bus {
            tx,
            open_run: None,
            holds: 0,
            active_calls: 0,
            busy_turns: 0,
            last_activity: Instant::now(),
        }
    }
}

static BUSES: Mutex<Option<HashMap<String, Arc<Mutex<Bus>>>>> = Mutex::new(None);
static NEXT_RUN: AtomicU64 = AtomicU64::new(1);

fn bus(template: &str) -> Arc<Mutex<Bus>> {
    let mut guard = BUSES.lock().unwrap_or_else(|p| p.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    Arc::clone(
        map.entry(template.to_string())
            .or_insert_with(|| Arc::new(Mutex::new(Bus::new()))),
    )
}

pub fn forget(template: &str) {
    let mut guard = BUSES.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(map) = guard.as_mut() {
        map.remove(template);
    }
}

pub fn emit(template: &str, item: Item) {
    let b = bus(template);
    let mut guard = b.lock().unwrap_or_else(|p| p.into_inner());
    guard.last_activity = Instant::now();
    let _ = guard.tx.send(item);
}

pub fn open(template: &str) -> Option<(u64, broadcast::Receiver<Item>)> {
    let b = bus(template);
    let mut guard = b.lock().unwrap_or_else(|p| p.into_inner());
    if guard.open_run.is_some() {
        return None;
    }
    let id = NEXT_RUN.fetch_add(1, Ordering::Relaxed);
    guard.open_run = Some(id);
    guard.last_activity = Instant::now();
    Some((id, guard.tx.subscribe()))
}

pub fn end(template: &str, run_id: u64) {
    let b = bus(template);
    let mut guard = b.lock().unwrap_or_else(|p| p.into_inner());
    if guard.open_run == Some(run_id) {
        guard.open_run = None;
    }
}

pub fn idle(template: &str, timeout: Duration) -> bool {
    let b = bus(template);
    let guard = b.lock().unwrap_or_else(|p| p.into_inner());
    guard.holds == 0
        && guard.active_calls == 0
        && guard.busy_turns == 0
        && guard.last_activity.elapsed() >= timeout
}

pub struct Hold {
    template: String,
}

impl Hold {
    pub fn new(template: &str) -> Self {
        let b = bus(template);
        let mut guard = b.lock().unwrap_or_else(|p| p.into_inner());
        guard.holds += 1;
        guard.last_activity = Instant::now();
        Hold {
            template: template.to_string(),
        }
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        let b = bus(&self.template);
        let mut guard = b.lock().unwrap_or_else(|p| p.into_inner());
        guard.holds = guard.holds.saturating_sub(1);
        guard.last_activity = Instant::now();
    }
}

pub struct Call {
    template: String,
}

impl Call {
    pub fn new(template: &str) -> Self {
        let b = bus(template);
        let mut guard = b.lock().unwrap_or_else(|p| p.into_inner());
        guard.active_calls += 1;
        guard.last_activity = Instant::now();
        Call {
            template: template.to_string(),
        }
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        let b = bus(&self.template);
        let mut guard = b.lock().unwrap_or_else(|p| p.into_inner());
        guard.active_calls = guard.active_calls.saturating_sub(1);
        guard.last_activity = Instant::now();
    }
}

pub struct TurnGuard {
    template: String,
}

impl TurnGuard {
    pub fn new(template: &str) -> Self {
        let b = bus(template);
        let mut guard = b.lock().unwrap_or_else(|p| p.into_inner());
        guard.busy_turns += 1;
        guard.last_activity = Instant::now();
        TurnGuard {
            template: template.to_string(),
        }
    }
}

impl Drop for TurnGuard {
    fn drop(&mut self) {
        let b = bus(&self.template);
        let mut guard = b.lock().unwrap_or_else(|p| p.into_inner());
        guard.busy_turns = guard.busy_turns.saturating_sub(1);
        guard.last_activity = Instant::now();
    }
}
