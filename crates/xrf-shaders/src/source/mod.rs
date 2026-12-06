//! HLSL and GLSL sources with their includes resolved as one renderer resolves them, and the interface a compiler
//! backend implements.

mod shader_renderer;
mod xray_shader;
mod xray_shader_compiler;
mod xray_shader_import;
mod xray_shader_import_reference;
mod xray_shader_load_error;
mod xray_shader_placeholder_compiler;
mod xray_shader_source_loader;

pub use shader_renderer::ShaderRenderer;
pub use xray_shader::XrayShader;
pub use xray_shader_compiler::XrayShaderCompiler;
pub use xray_shader_import::XrayShaderImport;
pub(crate) use xray_shader_import_reference::XrayShaderImportReference;
pub use xray_shader_load_error::XrayShaderLoadError;
pub use xray_shader_placeholder_compiler::XrayShaderPlaceholderCompiler;
pub use xray_shader_source_loader::XrayShaderSourceLoader;
