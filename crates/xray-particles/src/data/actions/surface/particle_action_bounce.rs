use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::actions::particle_action_type::ParticleActionType;
use crate::data::domain::particle_domain::ParticleDomain;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ParticleActionBounce {
  pub action_flags: u32,
  pub action_type: ParticleActionType,
  pub position: ParticleDomain,
  pub one_minus_friction: f32,
  pub resilience: f32,
  pub cutoff_sqr: f32,
}

impl ChunkReadWrite for ParticleActionBounce {
  /// Reads the action after its type.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      action_flags: reader.read_u32()?,
      action_type: reader.read_xr()?,
      position: reader.read_xr()?,
      one_minus_friction: reader.read_f32()?,
      resilience: reader.read_f32()?,
      cutoff_sqr: reader.read_f32()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(self.action_flags)?;
    writer.write_xr(&self.action_type)?;
    writer.write_xr(&self.position)?;
    writer.write_f32(self.one_minus_friction)?;
    writer.write_f32(self.resilience)?;
    writer.write_f32(self.cutoff_sqr)?;

    Ok(())
  }
}

impl LtxImportExport for ParticleActionBounce {
  fn import<L: LtxRead>(section_name: &str, ltx: &L) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "Particle action section '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      action_flags: section.read_field("action_flags")?,
      action_type: section.read_field("action_type")?,
      position: section.read_field("position")?,
      one_minus_friction: section.read_field("one_minus_friction")?,
      resilience: section.read_field("resilience")?,
      cutoff_sqr: section.read_field("cutoff_sqr")?,
    })
  }

  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite) -> XrfResult {
    ltx
      .with_section(section_name)
      .set("action_flags", self.action_flags)
      .set("action_type", self.action_type)
      .set("position", &self.position)
      .set("one_minus_friction", self.one_minus_friction)
      .set("resilience", self.resilience)
      .set("cutoff_sqr", self.cutoff_sqr);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::io::{Seek, SeekFrom, Write, read_to_string};

  use serde_json::to_string_pretty;
  use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_fs::File;
  use xrf_ltx::{Ltx, LtxImportExport};
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::data::actions::particle_action_type::ParticleActionType;
  use crate::data::actions::surface::particle_action_bounce::ParticleActionBounce;
  use crate::data::domain::particle_domain::ParticleDomain;

  #[test]
  fn test_read_write() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();
    let filename: String = GeneratedResources::sample_name(file!(), "read_write.chunk");

    let original: ParticleActionBounce = ParticleActionBounce {
      action_flags: 1,
      action_type: ParticleActionType::Bounce,
      position: ParticleDomain::new_mock(),
      one_minus_friction: 61.2,
      resilience: 1.0,
      cutoff_sqr: 4.35,
    };

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 88);

    let bytes_written: usize = writer.flush_chunk_into(&mut GeneratedResources::overwrite(&filename)?, 0)?;

    assert_eq!(bytes_written, 88);

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;

    assert_eq!(file.bytes_remaining(), 88 + 8);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?.read_child_by_index(0)?;

    assert_eq!(ParticleActionBounce::read(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();

    let original: ParticleActionBounce = ParticleActionBounce {
      action_flags: 1,
      action_type: ParticleActionType::Bounce,
      position: ParticleDomain::new_mock(),
      one_minus_friction: 30.2,
      resilience: 1.0,
      cutoff_sqr: 0.290,
    };

    original.export("data", &mut ltx)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(ParticleActionBounce::import("data", &source)?, original);

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: ParticleActionBounce = ParticleActionBounce {
      action_flags: 1,
      action_type: ParticleActionType::Bounce,
      position: ParticleDomain::new_mock(),
      one_minus_friction: 24.30,
      resilience: 1.1,
      cutoff_sqr: 0.453,
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);
    assert_eq!(
      original,
      serde_json::from_str::<ParticleActionBounce>(&serialized).map_serialization_err()?
    );

    Ok(())
  }
}
