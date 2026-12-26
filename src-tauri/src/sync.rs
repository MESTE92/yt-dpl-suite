//! Kleine Hilfen für Daten, die mehrere Threads gemeinsam nutzen.

use std::sync::{Mutex, MutexGuard, PoisonError};

/// Sperrt einen Mutex und arbeitet auch weiter, wenn ein anderer Thread abgestürzt ist.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
