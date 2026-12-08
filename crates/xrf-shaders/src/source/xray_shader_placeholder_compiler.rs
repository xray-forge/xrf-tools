use xrf_error::{XrfError, XrfResult};

use crate::source::{ShaderRenderer, XrayShader, XrayShaderCompiler};

/// Placeholder until a renderer-specific compiler backend is implemented.
pub struct XrayShaderPlaceholderCompiler;

impl XrayShaderCompiler for XrayShaderPlaceholderCompiler {
  fn compile(&self, _shader: &XrayShader, renderer: ShaderRenderer) -> XrfResult {
    Err(XrfError::unsupported(format!(
      "{} shader compilation is not implemented",
      renderer.display_name()
    )))
  }
}
