use xrf_error::XrfResult;

use crate::source::{ShaderRenderer, XrayShader};

/// Backend that compiles a resolved shader for one renderer.
pub trait XrayShaderCompiler {
  fn compile(&self, shader: &XrayShader, renderer: ShaderRenderer) -> XrfResult;
}
