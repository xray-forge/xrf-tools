use serde::Serialize;
use xray_shaders::ShaderCompilerFile;
use xrf_error::XrfResult;

use crate::describe::shader_compiler::archive_shader_compiler_shader::ArchiveShaderCompilerShader;
use crate::describe::source::ArchiveDescribeSource;

/// Description of the compiler shader library.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveShaderCompilerDescription {
  pub shaders: Vec<ArchiveShaderCompilerShader>,
}

impl ArchiveShaderCompilerDescription {
  /// Reads the compiler shader library of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a compiler shader library.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: ShaderCompilerFile = ShaderCompilerFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      shaders: ArchiveShaderCompilerShader::of_all(&file.shaders),
    })
  }
}
