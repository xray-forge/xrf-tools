//! Caller's input: the surface of each plugin and the import specifiers of the generated modules.

mod ipc_argument;
mod ipc_command_surface;
mod ipc_declaration;
mod mirror_imports;

pub use ipc_argument::IpcArgument;
pub use ipc_command_surface::IpcCommandSurface;
pub use ipc_declaration::IpcDeclaration;
pub use mirror_imports::MirrorImports;
