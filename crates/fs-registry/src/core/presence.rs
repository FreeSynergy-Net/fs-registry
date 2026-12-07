//! Which programs have a live session.
//!
//! Pattern: RAII / Guard — `enter` takes the ONE session of a name, dropping the [`LiveGuard`] gives it back.
//! A name has at most one live session: whoever comes second under a live name is refused, so a running
//! program can never be replaced by another process that only says its name.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

/// The names that have a live session.
#[derive(Default)]
pub struct Presence {
    live: Mutex<HashSet<String>>,
}

/// Frees the name of a program when its session ends.
pub struct LiveGuard {
    presence: Arc<Presence>,
    program: String,
}

impl Presence {
    /// Take the session of `program`; `None` while that name has a live session (check and take are one step).
    pub fn enter(self: &Arc<Self>, program: &str) -> Option<LiveGuard> {
        self.live
            .lock()
            .unwrap()
            .insert(program.to_owned())
            .then(|| LiveGuard {
                presence: self.clone(),
                program: program.to_owned(),
            })
    }

    /// Does `program` have a live session?
    pub fn is_live(&self, program: &str) -> bool {
        self.live.lock().unwrap().contains(program)
    }
}

impl Drop for LiveGuard {
    fn drop(&mut self) {
        self.presence.live.lock().unwrap().remove(&self.program);
    }
}
