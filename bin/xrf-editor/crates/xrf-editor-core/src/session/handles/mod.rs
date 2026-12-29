//! A domain's open sessions, one per handle: opening, restoring and releasing them.

mod session_close_listener;
mod session_opening;
mod session_release;
mod sessions;
mod sessions_state;

#[cfg(test)]
mod tests;

pub use session_opening::SessionOpening;
pub(crate) use session_release::SessionRelease;
pub use sessions::Sessions;
