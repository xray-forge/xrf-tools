//! Command registration, generated from the command domains each plugin crate declares.
//!
//! A crate lists its domains once in `ipc/domains.rs`: typed commands, raw commands returning bytes over IPC, bulk
//! routes returning bytes over the loopback transport, and job kinds. It expands the list through
//! [`define_runtime_domains!`](crate::define_runtime_domains) into one module per domain.
//!
//! The application's build script expands the same lists into the plugin and permission declarations, so wire names and
//! permissions have one source.

#[macro_use]
mod domains;
#[macro_use]
mod runtime;
mod unhandled_command;

#[cfg(test)]
mod tests;

#[doc(hidden)]
pub use unhandled_command::warn_on_unhandled_command;
#[cfg(feature = "typescript-bindings")]
pub use xrf_ipc_typescript::{IpcArgument, IpcCommandSurface, IpcDeclaration};

for_each_core_domain!(define_runtime_domains);
