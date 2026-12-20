//! Documents opened as sessions: snapshot-publishing slots, per-domain handles, releasing scopes, and commit changes.
//! Snapshots and parts come from `xrf-session`.

mod changes;
mod handles;
mod opening;
mod scopes;

pub(crate) use changes::SessionSubscriber;
pub use changes::{SessionChange, SessionRootChange};
pub(crate) use handles::SessionRelease;
pub use handles::{SessionOpening, Sessions};
pub(crate) use opening::Session;
pub use opening::SessionRestore;
pub(crate) use scopes::SessionBindings;
pub use scopes::{SessionScope, SessionScopes};
pub(crate) use xrf_session::SessionCarriedParts;
pub use xrf_session::{SessionDerived, SessionId, SessionPart, SessionPartId, SessionParts, SessionSnapshot};

#[cfg(test)]
mod tests;
