#![doc = include_str!("../README.md")]

mod collected;
mod enumerations;
mod input;
mod ipc_bindings_generator;
mod render;
mod typescript;
mod verify;

pub use input::{IpcArgument, IpcCommandSurface, IpcDeclaration, MirrorImports};
pub use ipc_bindings_generator::IpcBindingsGenerator;
pub use verify::SurfaceDrift;
