use xrf_error::XrfResult;

use crate::source::{ShaderRenderer, XrayShader};

/// Compiles a fully resolved X-Ray shader source tree for one renderer.
pub trait XrayShaderCompiler {
  fn compile(&self, shader: &XrayShader, renderer: ShaderRenderer) -> XrfResult;
}
