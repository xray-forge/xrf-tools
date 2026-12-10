//! Rendering the mirror: `types/` and `commands/`, the ownership deciding which module declares what, and the names a
//! plugin's modules declare.

mod command_module_renderer;
mod command_wrapper;
mod generated_mirror;
mod module_kind;
mod plugin_module;
mod type_module_renderer;
mod type_ownership;

pub(crate) use command_module_renderer::CommandModuleRenderer;
pub(crate) use command_wrapper::CommandWrapper;
pub(crate) use generated_mirror::GeneratedMirror;
pub(crate) use module_kind::ModuleKind;
pub(crate) use plugin_module::PluginModule;
pub(crate) use type_module_renderer::TypeModuleRenderer;
pub(crate) use type_ownership::TypeOwnership;
