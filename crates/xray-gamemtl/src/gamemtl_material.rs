use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, NamedFlag, XrayRead, XrayWrite};
use xrf_error::XrfResult;

use crate::gamemtl_acoustics::GameMtlAcoustics;
use crate::gamemtl_version::GameMtlVersion;

/// Game material, `SGameMtl` (`xrMaterialSystem/GameMtlLib.cpp`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameMtlMaterial {
  /// Library number of the material, which a collision face stores instead of the name.
  pub id: u32,
  pub name: String,
  /// Absent where the material has no description chunk.
  pub description: Option<String>,
  pub flags: u32,
  pub ph_friction: f32,
  pub ph_damping: f32,
  pub ph_spring: f32,
  pub ph_bounce_start_velocity: f32,
  pub ph_bouncing: f32,
  /// Share of a bullet let through, from 0 to 1, where 1 is straight through.
  pub shoot_factor: f32,
  pub bounce_damage_factor: f32,
  /// Visual transparency, from 0 to 1, where 1 is fully transparent.
  pub visual_transparency_factor: f32,
  /// Share of sound let through, from 0 to 1, where 1 is fully heard.
  pub sound_occlusion_factor: f32,
  /// Ease of walking through the material; below 1 the engine slows the walker down.
  pub flotation_factor: Option<f32>,
  /// Rate at which standing in the material costs health.
  pub injurious_speed: Option<f32>,
  pub density_factor: Option<f32>,
  /// Shoot factor in multiplayer.
  pub shoot_factor_mp: Option<f32>,
  /// Absent in every shipped library; the engine then takes a predefined set by name.
  pub acoustics: Option<GameMtlAcoustics>,
}

impl GameMtlMaterial {
  pub const MAIN_CHUNK_ID: u32 = 0x1000;
  pub const FLAGS_CHUNK_ID: u32 = 0x1001;
  pub const PHYSICS_CHUNK_ID: u32 = 0x1002;
  pub const FACTORS_CHUNK_ID: u32 = 0x1003;
  pub const FLOTATION_CHUNK_ID: u32 = 0x1004;
  pub const DESCRIPTION_CHUNK_ID: u32 = 0x1005;
  pub const INJURIOUS_CHUNK_ID: u32 = 0x1006;
  pub const DENSITY_CHUNK_ID: u32 = 0x1007;
  pub const FACTORS_MP_CHUNK_ID: u32 = 0x1008;
  pub const ACOUSTICS_CHUNK_ID: u32 = 0x1009;

  pub const FLAG_BREAKABLE: u32 = 1 << 0;
  pub const FLAG_BOUNCEABLE: u32 = 1 << 2;
  pub const FLAG_SKIDMARK: u32 = 1 << 3;
  pub const FLAG_BLOODMARK: u32 = 1 << 4;
  pub const FLAG_CLIMABLE: u32 = 1 << 5;
  /// Objects walk and fall through the material, as through grass.
  pub const FLAG_PASSABLE: u32 = 1 << 7;
  /// Material of moving objects; a pair exists only where at least one of its materials is dynamic.
  pub const FLAG_DYNAMIC: u32 = 1 << 8;
  pub const FLAG_LIQUID: u32 = 1 << 9;
  pub const FLAG_SUPPRESS_SHADOWS: u32 = 1 << 10;
  pub const FLAG_SUPPRESS_WALLMARKS: u32 = 1 << 11;
  pub const FLAG_ACTOR_OBSTACLE: u32 = 1 << 12;
  pub const FLAG_NO_RICOCHET: u32 = 1 << 13;
  /// Set by the editor on save where the injurious speed is not zero.
  pub const FLAG_INJURIOUS: u32 = 1 << 28;
  /// Set by the editor on save where the shoot factor is zero.
  pub const FLAG_SHOOTABLE: u32 = 1 << 29;
  /// Set by the editor on save where the visual transparency factor is zero.
  pub const FLAG_TRANSPARENT: u32 = 1 << 30;
  /// Set by the editor on save where the flotation factor is not one.
  pub const FLAG_SLOW_DOWN: u32 = 1 << 31;

  /// Every flag the engine names, in bit order.
  ///
  /// Bits 1 and 6 are the retired shootable and walk-on flags, which shipped libraries still set and nothing reads.
  pub const FLAG_NAMES: [NamedFlag; 16] = [
    NamedFlag::new(Self::FLAG_BREAKABLE, "breakable"),
    NamedFlag::new(Self::FLAG_BOUNCEABLE, "bounceable"),
    NamedFlag::new(Self::FLAG_SKIDMARK, "skidmark"),
    NamedFlag::new(Self::FLAG_BLOODMARK, "bloodmark"),
    NamedFlag::new(Self::FLAG_CLIMABLE, "climable"),
    NamedFlag::new(Self::FLAG_PASSABLE, "passable"),
    NamedFlag::new(Self::FLAG_DYNAMIC, "dynamic"),
    NamedFlag::new(Self::FLAG_LIQUID, "liquid"),
    NamedFlag::new(Self::FLAG_SUPPRESS_SHADOWS, "suppress shadows"),
    NamedFlag::new(Self::FLAG_SUPPRESS_WALLMARKS, "suppress wallmarks"),
    NamedFlag::new(Self::FLAG_ACTOR_OBSTACLE, "actor obstacle"),
    NamedFlag::new(Self::FLAG_NO_RICOCHET, "no ricochet"),
    NamedFlag::new(Self::FLAG_INJURIOUS, "injurious"),
    NamedFlag::new(Self::FLAG_SHOOTABLE, "shootable"),
    NamedFlag::new(Self::FLAG_TRANSPARENT, "transparent"),
    NamedFlag::new(Self::FLAG_SLOW_DOWN, "slow down"),
  ];

  /// Engine's flotation factor where the chunk is absent.
  pub const DEFAULT_FLOTATION_FACTOR: f32 = 1.0;
  /// Engine's injurious speed where the chunk is absent.
  pub const DEFAULT_INJURIOUS_SPEED: f32 = 0.0;
  /// Engine's density factor where the chunk is absent.
  pub const DEFAULT_DENSITY_FACTOR: f32 = 0.0;

  /// Creates a material with `SGameMtl`'s defaults and every optional chunk present, as `SGameMtl::Save` writes them.
  pub fn new(id: u32, name: impl Into<String>) -> Self {
    Self {
      id,
      name: name.into(),
      description: Some(String::new()),
      flags: 0,
      ph_friction: 1.0,
      ph_damping: 1.0,
      ph_spring: 1.0,
      ph_bounce_start_velocity: 0.0,
      ph_bouncing: 0.1,
      shoot_factor: 0.0,
      bounce_damage_factor: 1.0,
      visual_transparency_factor: 0.0,
      sound_occlusion_factor: 0.0,
      flotation_factor: Some(Self::DEFAULT_FLOTATION_FACTOR),
      injurious_speed: Some(Self::DEFAULT_INJURIOUS_SPEED),
      density_factor: Some(Self::DEFAULT_DENSITY_FACTOR),
      shoot_factor_mp: Some(0.0),
      acoustics: None,
    }
  }

  /// Reads one material from its chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk the engine asserts on is absent, or a chunk has the wrong size.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    let mut main: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::MAIN_CHUNK_ID)?;
    let id: u32 = main.read_u32()?;
    let name: String = main.read_w1251_string()?;

    main.ensure_read("All data should be read in game material main chunk")?;

    let mut physics: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::PHYSICS_CHUNK_ID)?;
    let mut factors: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::FACTORS_CHUNK_ID)?;

    let material: Self = Self {
      id,
      name,
      description: ChunkReader::read_optional_by_id(
        &chunks,
        Self::DESCRIPTION_CHUNK_ID,
        ChunkReader::read_w1251_string_payload,
      )?,
      flags: ChunkReader::find_required_by_id(&chunks, Self::FLAGS_CHUNK_ID)?.read_u32_payload()?,
      ph_friction: physics.read_f32()?,
      ph_damping: physics.read_f32()?,
      ph_spring: physics.read_f32()?,
      ph_bounce_start_velocity: physics.read_f32()?,
      ph_bouncing: physics.read_f32()?,
      shoot_factor: factors.read_f32()?,
      bounce_damage_factor: factors.read_f32()?,
      visual_transparency_factor: factors.read_f32()?,
      sound_occlusion_factor: factors.read_f32()?,
      flotation_factor: Self::read_optional_f32::<D>(&chunks, Self::FLOTATION_CHUNK_ID)?,
      injurious_speed: Self::read_optional_f32::<D>(&chunks, Self::INJURIOUS_CHUNK_ID)?,
      density_factor: Self::read_optional_f32::<D>(&chunks, Self::DENSITY_CHUNK_ID)?,
      shoot_factor_mp: Self::read_optional_f32::<D>(&chunks, Self::FACTORS_MP_CHUNK_ID)?,
      acoustics: ChunkReader::read_optional_by_id(&chunks, Self::ACOUSTICS_CHUNK_ID, Self::read_acoustics::<D>)?,
    };

    physics.ensure_read("All data should be read in game material physics chunk")?;
    factors.ensure_read("All data should be read in game material factors chunk")?;

    Ok(material)
  }

  /// Writes the material in the editor's chunk order.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    let mut main: ChunkWriter = ChunkWriter::new();

    main.write_u32(self.id)?;
    main.write_w1251_string(&self.name)?;
    main.flush_chunk_into(&mut writer.buffer, Self::MAIN_CHUNK_ID)?;

    if let Some(description) = &self.description {
      let mut chunk: ChunkWriter = ChunkWriter::new();

      chunk.write_w1251_string(description)?;
      chunk.flush_chunk_into(&mut writer.buffer, Self::DESCRIPTION_CHUNK_ID)?;
    }

    let mut flags: ChunkWriter = ChunkWriter::new();

    flags.write_u32(self.flags)?;
    flags.flush_chunk_into(&mut writer.buffer, Self::FLAGS_CHUNK_ID)?;

    let mut physics: ChunkWriter = ChunkWriter::new();

    physics.write_f32(self.ph_friction)?;
    physics.write_f32(self.ph_damping)?;
    physics.write_f32(self.ph_spring)?;
    physics.write_f32(self.ph_bounce_start_velocity)?;
    physics.write_f32(self.ph_bouncing)?;
    physics.flush_chunk_into(&mut writer.buffer, Self::PHYSICS_CHUNK_ID)?;

    let mut factors: ChunkWriter = ChunkWriter::new();

    factors.write_f32(self.shoot_factor)?;
    factors.write_f32(self.bounce_damage_factor)?;
    factors.write_f32(self.visual_transparency_factor)?;
    factors.write_f32(self.sound_occlusion_factor)?;
    factors.flush_chunk_into(&mut writer.buffer, Self::FACTORS_CHUNK_ID)?;

    // `SGameMtl::Save` writes the multiplayer factor before the next three chunks, unlike the order `Load` reads.
    // Keeping it reproduces a shipped library byte for byte.
    Self::write_optional_f32(writer, Self::FACTORS_MP_CHUNK_ID, self.shoot_factor_mp)?;
    Self::write_optional_f32(writer, Self::FLOTATION_CHUNK_ID, self.flotation_factor)?;
    Self::write_optional_f32(writer, Self::INJURIOUS_CHUNK_ID, self.injurious_speed)?;
    Self::write_optional_f32(writer, Self::DENSITY_CHUNK_ID, self.density_factor)?;

    if let Some(acoustics) = &self.acoustics {
      let mut chunk: ChunkWriter = ChunkWriter::new();

      acoustics.write(&mut chunk)?;
      chunk.flush_chunk_into(&mut writer.buffer, Self::ACOUSTICS_CHUNK_ID)?;
    }

    Ok(())
  }

  /// Reads an optional single-float chunk, or returns `None` where it is absent.
  fn read_optional_f32<D: ChunkDataSource>(chunks: &[ChunkReader<D>], id: u32) -> XrfResult<Option<f32>> {
    ChunkReader::read_optional_by_id(chunks, id, ChunkReader::read_f32_payload)
  }

  /// Reads the acoustics chunk, requiring all of it to be consumed.
  fn read_acoustics<D: ChunkDataSource>(chunk: &mut ChunkReader<D>) -> XrfResult<GameMtlAcoustics> {
    let acoustics: GameMtlAcoustics = GameMtlAcoustics::read::<D>(chunk)?;

    chunk.ensure_read("All data should be read in game material acoustics chunk")?;

    Ok(acoustics)
  }

  /// Writes an optional single-float chunk, or nothing for `None`.
  fn write_optional_f32(writer: &mut ChunkWriter, id: u32, value: Option<f32>) -> XrfResult {
    if let Some(value) = value {
      let mut chunk: ChunkWriter = ChunkWriter::new();

      chunk.write_f32(value)?;
      chunk.flush_chunk_into(&mut writer.buffer, id)?;
    }

    Ok(())
  }

  /// Returns whether objects walk and fall through the material, as through grass.
  pub const fn is_passable(&self) -> bool {
    self.flags & Self::FLAG_PASSABLE != 0
  }

  /// Returns whether the material is for moving objects.
  ///
  /// The engine asserts it of a bone's material and refuses it for a level's collision faces.
  pub const fn is_dynamic(&self) -> bool {
    self.flags & Self::FLAG_DYNAMIC != 0
  }

  /// Returns the names of the set flags.
  pub fn get_named_flags(&self) -> Vec<&'static str> {
    NamedFlag::list_set_names(&Self::FLAG_NAMES, self.flags)
  }

  /// Returns the flotation factor, or the engine's default where it is absent.
  pub fn get_flotation_factor(&self) -> f32 {
    self.flotation_factor.unwrap_or(Self::DEFAULT_FLOTATION_FACTOR)
  }

  /// Returns the injurious speed, or the engine's default where it is absent.
  pub fn get_injurious_speed(&self) -> f32 {
    self.injurious_speed.unwrap_or(Self::DEFAULT_INJURIOUS_SPEED)
  }

  /// Returns the density factor, or the engine's default where it is absent.
  pub fn get_density_factor(&self) -> f32 {
    self.density_factor.unwrap_or(Self::DEFAULT_DENSITY_FACTOR)
  }

  /// Returns the multiplayer shoot factor, or the single-player one where it is absent.
  pub fn get_shoot_factor_mp(&self) -> f32 {
    self.shoot_factor_mp.unwrap_or(self.shoot_factor)
  }

  /// Returns the acoustics, or [`GameMtlAcoustics::get_default`] for the name where they are absent.
  pub fn get_acoustics(&self) -> GameMtlAcoustics {
    self
      .acoustics
      .unwrap_or_else(|| GameMtlAcoustics::get_default(&self.name, self.sound_occlusion_factor))
  }

  /// Returns the game `SGameMtl::Load` takes the material for, by its newest chunk.
  pub const fn get_game_version(&self) -> GameMtlVersion {
    if self.shoot_factor_mp.is_some() {
      GameMtlVersion::CallOfPripyat
    } else if self.density_factor.is_some() {
      GameMtlVersion::ClearSky
    } else {
      GameMtlVersion::ShadowOfChernobyl
    }
  }
}
