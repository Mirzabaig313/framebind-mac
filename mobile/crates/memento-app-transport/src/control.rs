//! The token and the deadline a session's calls carry, and the handle that switches them.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use framebind_core::plugin::CancelToken;

/// The whole-request deadline of a session's calls, to the last byte of the body: memento-core's
/// transport contract.
pub const REQUEST_DEADLINE: Duration = Duration::from_secs(30);

/// The token and the deadline the next call takes.
struct Current {
    token: CancelToken,
    deadline: Duration,
}

/// What `PluginTransport` and its `TransportControl` share.
#[derive(Clone)]
pub(crate) struct Shared(Arc<Mutex<Current>>);

impl Shared {
    pub(crate) fn new(token: CancelToken) -> Shared {
        Shared(Arc::new(Mutex::new(Current {
            token,
            deadline: REQUEST_DEADLINE,
        })))
    }

    /// The token and the deadline for one call. The lock is held for the copy only, never
    /// across the call, so `use_token` never waits for the network.
    pub(crate) fn current(&self) -> (CancelToken, Duration) {
        let current = self.lock();
        (current.token.clone(), current.deadline)
    }

    /// A poisoned lock is taken over: `Current` is only ever written whole.
    fn lock(&self) -> MutexGuard<'_, Current> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Switches the token and the deadline of the calls a `PluginTransport` makes from now on.
///
/// `Send + Sync`. A call already sent keeps the token and the deadline it was sent with, so a
/// session's end can cancel its old token while a last call, such as the sign-out, goes out
/// with a fresh one and a shorter deadline. `Debug` shows the deadline only.
pub struct TransportControl {
    shared: Shared,
}

impl TransportControl {
    pub(crate) fn new(shared: Shared) -> TransportControl {
        TransportControl { shared }
    }

    /// Later calls carry `token` and `deadline`. A deadline of 0 or over the plugin's
    /// `MAX_DEADLINE_MS` makes each later call fail `ApiError::InvalidInput("request")` with
    /// nothing sent, as the plugin refuses it.
    pub fn use_token(&self, token: CancelToken, deadline: Duration) {
        let mut current = self.shared.lock();
        let old = std::mem::replace(&mut *current, Current { token, deadline });
        drop(current);
        // Outside the lock: it may be the old token's last reference.
        drop(old);
    }
}

impl fmt::Debug for TransportControl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (_, deadline) = self.shared.current();
        f.debug_struct("TransportControl")
            .field("deadline", &deadline)
            .finish()
    }
}
