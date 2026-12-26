//! Scopes that hold session handles, one per tool and window, and release them when the tool or window closes.

mod session_bindings;
mod session_scope;
mod session_scopes;

pub(crate) use session_bindings::SessionBindings;
pub use session_scope::SessionScope;
pub use session_scopes::SessionScopes;
