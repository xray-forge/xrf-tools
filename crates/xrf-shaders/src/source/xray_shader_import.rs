use crate::source::{XrayShader, XrayShaderImportReference};

/// Resolved include of a shader source, with the path and line it was written with.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XrayShaderImport {
  line_number: usize,
  path: String,
  shader: Box<XrayShader>,
}

impl XrayShaderImport {
  pub(crate) fn from_reference(reference: XrayShaderImportReference, shader: XrayShader) -> Self {
    Self {
      line_number: reference.line_number(),
      path: reference.into_path(),
      shader: Box::new(shader),
    }
  }

  pub fn line_number(&self) -> usize {
    self.line_number
  }

  pub fn path(&self) -> &str {
    &self.path
  }

  pub fn shader(&self) -> &XrayShader {
    &self.shader
  }
}
