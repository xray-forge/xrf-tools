use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayWrite};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};

use crate::compiler_table::ShaderCompilerShader;

/// Level compiler's shader table, `shaders_xrlc.xr`: the per-shader settings a level is baked with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShaderCompilerFile {
  pub shaders: Vec<ShaderCompilerShader>,
}

impl ShaderCompilerFile {
  /// Path of the table under `$game_data$`, which the level compiler's `Shader_xrLC_LIB` loads.
  pub const FILE_NAME: &'static str = "shaders_xrlc.xr";

  /// Reads the table from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened or is not a valid table.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Compiler shader library was not read")?)
  }

  /// Reads the table from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not a valid table.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads the table from bytes, for one stored in an archive.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a valid table.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads the table from a chunk reader.
  ///
  /// # Errors
  ///
  /// Returns an error when the size is not a whole number of records, which the engine asserts too, or a record is
  /// invalid.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let size: u64 = reader.read_bytes_remain();

    if !size.is_multiple_of(ShaderCompilerShader::SERIALIZED_SIZE) {
      return Err(XrfError::invalid(format!(
        "Unexpected compiler shader library of {size} bytes, expected whole {}-byte records",
        ShaderCompilerShader::SERIALIZED_SIZE
      )));
    }

    let count: u64 = size / ShaderCompilerShader::SERIALIZED_SIZE;
    let mut shaders: Vec<ShaderCompilerShader> =
      reader.reserve_declared(count, ShaderCompilerShader::SERIALIZED_SIZE, "compiler shaders")?;

    for _ in 0..count {
      shaders.push(ShaderCompilerShader::read(reader)?);
    }

    reader.ensure_read("Expect all data to be read from compiler shader library")?;

    Ok(Self { shaders })
  }

  /// Writes the table as the plain array `Shader_xrLC_LIB::Save` writes, byte for byte as it was read.
  ///
  /// # Errors
  ///
  /// Returns an error when a name does not fill its fixed field, or the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    for shader in &self.shaders {
      writer.buffer.extend_from_slice(&shader.write_name()?);
      writer.write_u32(shader.flags)?;
      writer.write_f32(shader.vertex_translucency)?;
      writer.write_f32(shader.vertex_ambient)?;
      writer.write_f32(shader.lightmap_density)?;
    }

    Ok(())
  }

  /// Finds a shader by name, ignoring ASCII case as `Shader_xrLC_LIB::GetID` does.
  pub fn find_shader(&self, name: &str) -> Option<&ShaderCompilerShader> {
    self
      .shaders
      .iter()
      .find(|shader| shader.name.eq_ignore_ascii_case(name))
  }
}
