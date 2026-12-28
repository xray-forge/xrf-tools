use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayWrite};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite, META_TYPE_FIELD};

use crate::data::group::particle_group_effect::ParticleGroupEffect;
use crate::data::group::particle_group_effect_old::ParticleGroupEffectOld;
use crate::data::particle_description::ParticleDescription;
use crate::data::particle_record_chunks::ParticleRecordChunks;

/// A sequence of effects, the engine's `CPGDef` (`Layers/xrRender/ParticleGroup.cpp`).
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParticleGroup {
  pub version: u16,
  pub name: String,
  pub flags: u32,
  /// Seconds the group plays, as stored; [`Self::get_time_limit`] gives the limit the engine uses.
  pub time_limit: f32,
  pub effects: Vec<ParticleGroupEffect>,
  pub description: Option<ParticleDescription>,
  /// Effects in the layout Shadow of Chernobyl reads when `effects` is absent.
  pub effects_old: Option<Vec<ParticleGroupEffectOld>>,
}

impl ParticleGroup {
  pub const META_TYPE: &'static str = "particle_group";

  /// `PGD_VERSION`, the only version `CPGDef::Load` reads; any other fails the whole library's load.
  pub const VERSION: u16 = 3;

  pub const VERSION_CHUNK_ID: u32 = 1;
  pub const NAME_CHUNK_ID: u32 = 2;
  pub const FLAGS_CHUNK_ID: u32 = 3;
  pub const EFFECTS_CHUNK_ID: u32 = 4;
  pub const TIME_LIMIT_CHUNK_ID: u32 = 5;
  pub const DESCRIPTION_CHUNK_ID: u32 = 6;
  pub const EFFECTS2_CHUNK_ID: u32 = 7;

  fn get_description_section(section_name: &str) -> String {
    format!("{section_name}.description")
  }

  /// Returns the seconds the group plays, as `CPGDef::Load` sets them: the stored limit when above zero, otherwise the
  /// latest `time_1` of its effects. Zero or less loops.
  pub fn get_time_limit(&self) -> f32 {
    if self.time_limit > 0.0 {
      self.time_limit
    } else {
      self
        .effects
        .iter()
        .fold(self.time_limit, |limit, effect| limit.max(effect.time_1))
    }
  }
}

impl ChunkReadWrite for ParticleGroup {
  /// Reads a group as `CPGDef::Load` does: missing effects read as none and a missing time limit as zero.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the chunk when a required one is missing or any is malformed, or when the version
  /// is not [`Self::VERSION`].
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    let version: u16 =
      ParticleRecordChunks::read_required(&chunks, Self::VERSION_CHUNK_ID, "version", |it| it.read_u16_payload())?;

    if version != Self::VERSION {
      return Err(XrfError::invalid(format!(
        "Failed to read particle group of version {version}, only version {} is read by the engine",
        Self::VERSION
      )));
    }

    let particle_group: Self = Self {
      version,
      name: ParticleRecordChunks::read_required(&chunks, Self::NAME_CHUNK_ID, "name", |it| {
        it.read_w1251_string_payload()
      })?,
      flags: ParticleRecordChunks::read_required(&chunks, Self::FLAGS_CHUNK_ID, "flags", |it| it.read_u32_payload())?,
      effects: ParticleRecordChunks::read_optional(&chunks, Self::EFFECTS_CHUNK_ID, "effects", |it| it.read_xr_list())?
        .unwrap_or_default(),
      time_limit: ParticleRecordChunks::read_optional(&chunks, Self::TIME_LIMIT_CHUNK_ID, "time_limit", |it| {
        it.read_f32_payload()
      })?
      .unwrap_or(0.0),
      description: ParticleRecordChunks::read_optional(&chunks, Self::DESCRIPTION_CHUNK_ID, "description", |it| {
        ParticleDescription::read(it)
      })?,
      effects_old: ParticleRecordChunks::read_optional(&chunks, Self::EFFECTS2_CHUNK_ID, "old effects", |it| {
        it.read_xr_list()
      })?,
    };

    reader.ensure_read("Expect groups chunk to be ended")?;

    Ok(particle_group)
  }

  /// Writes the group into the chunk writer.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    let mut version_chunk_writer: ChunkWriter = ChunkWriter::new();
    version_chunk_writer.write_u16(self.version)?;
    version_chunk_writer.flush_chunk_into(writer, Self::VERSION_CHUNK_ID)?;

    let mut name_chunk_writer: ChunkWriter = ChunkWriter::new();
    name_chunk_writer.write_w1251_string(&self.name)?;
    name_chunk_writer.flush_chunk_into(writer, Self::NAME_CHUNK_ID)?;

    // The SDK writes the description after the name, as in an effect.
    if let Some(description) = &self.description {
      let mut description_chunk_writer: ChunkWriter = ChunkWriter::new();
      description.write(&mut description_chunk_writer)?;
      description_chunk_writer.flush_chunk_into(writer, Self::DESCRIPTION_CHUNK_ID)?;
    }

    let mut flags_chunk_writer: ChunkWriter = ChunkWriter::new();
    flags_chunk_writer.write_u32(self.flags)?;
    flags_chunk_writer.flush_chunk_into(writer, Self::FLAGS_CHUNK_ID)?;

    let mut effects_chunk_writer: ChunkWriter = ChunkWriter::new();
    effects_chunk_writer.write_xr_list(&self.effects)?;
    effects_chunk_writer.flush_chunk_into(writer, Self::EFFECTS_CHUNK_ID)?;

    let mut time_limit_chunk_writer: ChunkWriter = ChunkWriter::new();
    time_limit_chunk_writer.write_f32(self.time_limit)?;
    time_limit_chunk_writer.flush_chunk_into(writer, Self::TIME_LIMIT_CHUNK_ID)?;

    if let Some(effects_old) = &self.effects_old
      && !effects_old.is_empty()
    {
      let mut effects_old_chunk_writer: ChunkWriter = ChunkWriter::new();
      effects_old_chunk_writer.write_xr_list(effects_old)?;
      effects_old_chunk_writer.flush_chunk_into(writer, Self::EFFECTS2_CHUNK_ID)?;
    }

    Ok(())
  }
}

impl LtxImportExport for ParticleGroup {
  /// Imports the group from its LTX sections.
  fn import<L: LtxRead>(section_name: &str, ltx: &L) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "Particle group section '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    let meta_type: String = section.read_field(META_TYPE_FIELD)?;

    XrfError::ensure_equal(meta_type.as_str(), Self::META_TYPE, "Particle group meta type")?;

    let effects_old: Vec<ParticleGroupEffectOld> = ParticleGroupEffectOld::import_list(section_name, ltx)?;

    Ok(Self {
      version: section.read_field("version")?,
      name: section.read_field("name")?,
      flags: section.read_field("flags")?,
      time_limit: section.read_field("time_limit")?,
      effects: ParticleGroupEffect::import_list(section_name, ltx)?,
      description: ParticleDescription::import_optional(&Self::get_description_section(section_name), ltx)?,
      effects_old: if effects_old.is_empty() {
        None
      } else {
        Some(effects_old)
      },
    })
  }

  /// Exports the group into LTX sections.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite) -> XrfResult {
    ltx
      .with_section(section_name)
      .set(META_TYPE_FIELD, Self::META_TYPE)
      .set("version", self.version)
      .set("name", &self.name)
      .set("flags", self.flags)
      .set("time_limit", self.time_limit);

    ParticleGroupEffect::export_list(&self.effects, section_name, ltx)?;

    if let Some(description) = &self.description {
      description.export(&Self::get_description_section(section_name), ltx)?;
    }

    if let Some(effects_old) = &self.effects_old {
      ParticleGroupEffectOld::export_list(effects_old, section_name, ltx)?;
    }

    Ok(())
  }
}
