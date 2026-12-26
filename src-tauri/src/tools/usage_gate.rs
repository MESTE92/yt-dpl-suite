//! Sorgt dafür, dass Programme nie während eines Downloads ausgetauscht werden.

use std::sync::{Arc, Mutex};

use crate::sync::lock;

type IdleTask = Box<dyn FnOnce() + Send>;

/// Zählt laufende yt-dlp-Aufrufe und verschiebt Austausche bis zum letzten Ende.
#[derive(Default)]
pub struct UsageGate {
    state: Mutex<GateState>,
}

#[derive(Default)]
struct GateState {
    active_users: usize,
    waiting_tasks: Vec<IdleTask>,
}

/// Solange diese Marke lebt, gelten die Programme als benutzt.
pub struct UsageGuard {
    gate: Arc<UsageGate>,
}

impl UsageGate {
    /// Meldet eine Benutzung an. Sie endet, wenn die Marke gelöscht wird.
    pub fn enter(self: &Arc<Self>) -> UsageGuard {
        lock(&self.state).active_users += 1;
        UsageGuard {
            gate: Arc::clone(self),
        }
    }

    /// Führt die Aufgabe sofort aus oder nach der letzten Benutzung.
    pub fn run_when_idle(&self, task: impl FnOnce() + Send + 'static) {
        let mut state = lock(&self.state);
        if state.active_users == 0 {
            // Die Sperre bleibt bestehen, damit währenddessen nichts starten kann.
            task();
        } else {
            state.waiting_tasks.push(Box::new(task));
        }
    }

    pub fn is_in_use(&self) -> bool {
        lock(&self.state).active_users > 0
    }
}

impl Drop for UsageGuard {
    fn drop(&mut self) {
        let mut state = lock(&self.gate.state);
        state.active_users -= 1;
        if state.active_users == 0 {
            for task in std::mem::take(&mut state.waiting_tasks) {
                task();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn task_runs_immediately_when_nothing_is_active() {
        let gate = Arc::new(UsageGate::default());
        let run_count = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&run_count);
        gate.run_when_idle(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(run_count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn task_waits_for_the_last_download() {
        let gate = Arc::new(UsageGate::default());
        let run_count = Arc::new(AtomicUsize::new(0));
        let (first, second) = (gate.enter(), gate.enter());
        let counter = Arc::clone(&run_count);
        gate.run_when_idle(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        });
        drop(first);
        assert_eq!(run_count.load(Ordering::SeqCst), 0);
        drop(second);
        assert_eq!(run_count.load(Ordering::SeqCst), 1);
        assert!(!gate.is_in_use());
    }
}
