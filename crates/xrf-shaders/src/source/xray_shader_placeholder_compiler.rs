use xrf_error::{XrfError, XrfResult};

use crate::source::{ShaderRenderer, XrayShader, XrayShaderCompiler};

/// Compiler that always fails with an unsupported error, until a real backend exists.
pub struct XrayShaderPlaceholderCompiler;

impl XrayShaderCompiler for XrayShaderPlaceholderCompiler {
  fn compile(&self, _shader: &XrayShader, renderer: ShaderRenderer) -> XrfResult {
    Err(XrfError::unsupported(format!(
      "{} shader compilation is not implemented",
      renderer.display_name()
    )))
  }
}
