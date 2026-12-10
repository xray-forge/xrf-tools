//! What the caller hands a run: each plugin's surface, and how the generated modules address one another and the
//! runtime beside them.

mod ipc_argument;
mod ipc_command_surface;
mod ipc_declaration;
mod mirror_imports;

pub use ipc_argument::IpcArgument;
pub use ipc_command_surface::IpcCommandSurface;
pub use ipc_declaration::IpcDeclaration;
pub use mirror_imports::MirrorImports;
