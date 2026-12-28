//! Modules of a dump, and their files on this machine.

mod dump_module;
mod module_id;
mod module_image;

pub(crate) use dump_module::DumpModule;
pub(crate) use module_id::ModuleId;
pub(crate) use module_image::ModuleImage;
