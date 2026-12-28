use std::io::Write;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReadWriteList, ChunkReader, ChunkWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite, META_TYPE_FIELD};
use xrf_text::UrlBase64;

use crate::data::editor::particle_editor_action::ParticleEditorAction;

/// Editor actions of an effect as the SDK stores them (`PED_CHUNK_EDATA`), kept as raw bytes.
///
/// The engine never reads this chunk, so a library whose editor data does not decode still plays.
/// [`Self::read_actions`] decodes it on request; the data of every shipped library decodes.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ParticleEffectEditorData {
  pub value: Vec<u8>,
}

impl ParticleEffectEditorData {
  pub const META_TYPE: &'static str = "editor_data";

  /// Returns the editor actions in the effect's order, disabled ones included.
  ///
  /// # Errors
  ///
  /// Returns an error for an action type or version the SDK never used, a list that ends early, or bytes after the last
  /// action.
  pub fn read_actions(&self) -> XrfResult<Vec<ParticleEditorAction>> {
    ParticleEditorAction::read_list(&mut ChunkReader::from_bytes(&self.value)?)
  }

  /// Creates the chunk from `actions`, as `CPEDef::Save` writes them.
  ///
  /// # Errors
  ///
  /// Returns an error when there are more actions than the count field holds.
  pub fn from_actions(actions: &[ParticleEditorAction]) -> XrfResult<Self> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    ParticleEditorAction::write_list(&mut writer, actions)?;

    Ok(Self {
      value: writer.into_bytes(),
    })
  }
}

impl ChunkReadWrite for ParticleEffectEditorData {
  /// Reads the whole chunk as raw bytes.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let particle_description: Self = Self {
      value: reader.read_remaining()?,
    };

    reader.ensure_read("Expect particle editor data chunk to be ended")?;

    Ok(particle_description)
  }

  /// Writes the raw bytes back.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_all(&self.value)?;

    Ok(())
  }
}

impl LtxImportExport for ParticleEffectEditorData {
  /// Imports the raw bytes from an LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "Particle effect editor data section '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    let meta_type: String = section.read_field(META_TYPE_FIELD)?;

    XrfError::ensure_equal(meta_type.as_str(), Self::META_TYPE, "Particle editor data meta type")?;

    Ok(Self {
      value: UrlBase64::decode(&section.read_field::<String>("value")?)?,
    })
  }

  /// Exports the raw bytes into an LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite) -> XrfResult {
    ltx
      .with_section(section_name)
      .set(META_TYPE_FIELD, Self::META_TYPE)
      .set("value", UrlBase64::encode(&self.value));

    Ok(())
  }
}
