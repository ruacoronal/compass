//! Arka plan isleri: ilerleme, duraklatma, iptal.
use parking_lot::{Mutex, RwLock};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering::*};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const RUN: u8 = 0;
pub const DONE: u8 = 1;
pub const CANCELLED: u8 = 2;
pub const FAILED: u8 = 3;

#[derive(Debug)]
pub struct Cancelled;
impl std::fmt::Display for Cancelled { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("İptal edildi") } }
impl std::error::Error for Cancelled {}

pub struct Job {
    pub id: u64,
    pub kind: &'static str,
    pub title: String,
    pub total: AtomicU64,
    pub done: AtomicU64,
    pub items: AtomicU64,
    pub items_done: AtomicU64,
    pub state: AtomicU8,
    pub cancel: AtomicBool,
    pub pause: AtomicBool,
    cur: Mutex<String>,
    errors: Mutex<(u64, Vec<String>)>,
    pub result: Mutex<Value>,
    started: Instant,
    ended: Mutex<Option<f64>>,
}

impl Job {
    pub fn detached() -> Arc<Job> { Self::new(0, "test", String::new()) }
    fn new(id: u64, kind: &'static str, title: String) -> Arc<Job> {
        Arc::new(Job {
            id, kind, title, total: 0.into(), done: 0.into(), items: 0.into(), items_done: 0.into(), state: RUN.into(),
            cancel: false.into(), pause: false.into(), cur: Default::default(), errors: Default::default(),
            result: Mutex::new(Value::Null), started: Instant::now(), ended: Mutex::new(None),
        })
    }
    /// Uzun dongulerde cagrilir: iptali bildirir, duraklatmada bekler.
    pub fn tick(&self) -> Result<(), Cancelled> {
        while self.pause.load(Relaxed) && !self.cancel.load(Relaxed) { std::thread::sleep(Duration::from_millis(80)); }
        if self.cancel.load(Relaxed) { Err(Cancelled) } else { Ok(()) }
    }
    pub fn at(&self, s: impl Into<String>) { *self.cur.lock() = s.into(); }
    pub fn add(&self, bytes: u64) { self.done.fetch_add(bytes, Relaxed); }
    pub fn item(&self) { self.items_done.fetch_add(1, Relaxed); }
    pub fn error(&self, what: impl std::fmt::Display, e: impl std::fmt::Display) {
        let mut g = self.errors.lock();
        g.0 += 1;
        if g.1.len() < 200 { g.1.push(format!("{what}: {e}")); }
    }
    pub fn error_count(&self) -> u64 { self.errors.lock().0 }
    pub fn errors(&self) -> Vec<String> { self.errors.lock().1.clone() }
    pub fn json(&self, full: bool) -> Value {
        let e = self.errors.lock();
        json!({
            "id": self.id, "kind": self.kind, "title": self.title, "state": self.state.load(Relaxed), "paused": self.pause.load(Relaxed),
            "total": self.total.load(Relaxed), "done": self.done.load(Relaxed), "items": self.items.load(Relaxed), "itemsDone": self.items_done.load(Relaxed),
            "cur": *self.cur.lock(), "nerr": e.0, "errors": if full { e.1.clone() } else { e.1.iter().take(5).cloned().collect::<Vec<_>>() },
            "secs": self.ended.lock().unwrap_or_else(|| self.started.elapsed().as_secs_f64()),
            "result": if full || self.state.load(Relaxed) != RUN && !matches!(self.kind, "dups" | "sync-plan") { self.result.lock().clone() } else { Value::Null },
        })
    }
}

#[derive(Default)]
pub struct Jobs { list: RwLock<Vec<Arc<Job>>>, next: AtomicU64 }

impl Jobs {
    pub fn spawn(&self, kind: &'static str, title: impl Into<String>, f: impl FnOnce(&Arc<Job>) -> anyhow::Result<Value> + Send + 'static) -> Arc<Job> {
        let job = Job::new(self.next.fetch_add(1, Relaxed) + 1, kind, title.into());
        {
            let mut l = self.list.write();
            // Bitmis islerin yalnizca son 30'u tutulur.
            let old = l.iter().filter(|j| j.state.load(Relaxed) != RUN).count();
            if old > 30 { if let Some(p) = l.iter().position(|j| j.state.load(Relaxed) != RUN) { l.remove(p); } }
            l.push(job.clone());
        }
        let j = job.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&j)));
            let st = match r {
                Ok(Ok(v)) => { *j.result.lock() = v; DONE }
                Ok(Err(e)) if e.is::<Cancelled>() => CANCELLED,
                Ok(Err(e)) => { j.error("Hata", format!("{e:#}")); FAILED }
                Err(_) => { j.error("Hata", "beklenmeyen iç hata"); FAILED }
            };
            *j.ended.lock() = Some(j.started.elapsed().as_secs_f64());
            j.state.store(st, SeqCst);
        });
        job
    }
    pub fn get(&self, id: u64) -> Option<Arc<Job>> { self.list.read().iter().find(|j| j.id == id).cloned() }
    pub fn json(&self) -> Value { Value::Array(self.list.read().iter().map(|j| j.json(false)).collect()) }
    pub fn clear(&self) { self.list.write().retain(|j| j.state.load(Relaxed) == RUN); }
    pub fn busy(&self) -> bool { self.list.read().iter().any(|j| j.state.load(Relaxed) == RUN) }
}
