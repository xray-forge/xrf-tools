use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};

use crate::environment::eax_environment::EaxEnvironment;

/// Reverb preset, `CSoundRender_Environment` (`xrSound/SoundRender_Environment.cpp`): the EAX 2 listener properties the
/// engine sets while the listener is in a space the level marks with it. The default holds the EAX defaults and an
/// empty name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundEnvironment {
  /// Name a level's sound environments refer to the preset by.
  pub name: String,
  /// Room effect level at low frequencies, in hundredths of a decibel.
  pub room: f32,
  /// Room effect level at high frequencies relative to low ones, in hundredths of a decibel.
  pub room_hf: f32,
  /// Rolloff of the room effect with distance, as DirectSound's rolloff factor for the direct sound.
  pub room_rolloff_factor: f32,
  /// Decay time of the reverberation at low frequencies, in seconds.
  pub decay_time: f32,
  /// Ratio of the decay time at high frequencies to the one at low frequencies.
  pub decay_hf_ratio: f32,
  /// Early reflections level relative to the room effect, in hundredths of a decibel.
  pub reflections: f32,
  /// Delay before the first reflection, in seconds.
  pub reflections_delay: f32,
  /// Late reverberation level relative to the room effect, in hundredths of a decibel.
  pub reverb: f32,
  /// Delay from the first reflection to the late reverberation, in seconds.
  pub reverb_delay: f32,
  /// Apparent size of the space, in metres.
  pub environment_size: f32,
  /// Echo density in the reverberation decay, from 0 to 1.
  pub environment_diffusion: f32,
  /// Air absorption at 5 kHz, in hundredths of a decibel per metre.
  pub air_absorption_hf: f32,
  /// Room the preset was authored from, stored only by version 4 presets. It alone decides [`Self::get_version`].
  pub environment: Option<EaxEnvironment>,
}

impl SoundEnvironment {
  /// Oldest version `CSoundRender_Environment::load` reads; it skips older records.
  pub const MINIMUM_VERSION: u32 = 3;

  /// First version that stores the EAX room, and the one the engine's `save` writes, `sdef_env_version`.
  pub const ENVIRONMENT_VERSION: u32 = 4;

  /// Versions that can be read and written.
  pub const SUPPORTED_VERSIONS: [u32; 2] = [Self::MINIMUM_VERSION, Self::ENVIRONMENT_VERSION];

  pub const ROOM_RANGE: RangeInclusive<f32> = -10000.0..=0.0;
  pub const ROOM_HF_RANGE: RangeInclusive<f32> = -10000.0..=0.0;
  pub const ROOM_ROLLOFF_FACTOR_RANGE: RangeInclusive<f32> = 0.0..=10.0;
  pub const DECAY_TIME_RANGE: RangeInclusive<f32> = 0.1..=20.0;
  pub const DECAY_HF_RATIO_RANGE: RangeInclusive<f32> = 0.1..=2.0;
  pub const REFLECTIONS_RANGE: RangeInclusive<f32> = -10000.0..=1000.0;
  pub const REFLECTIONS_DELAY_RANGE: RangeInclusive<f32> = 0.0..=0.3;
  pub const REVERB_RANGE: RangeInclusive<f32> = -10000.0..=2000.0;
  pub const REVERB_DELAY_RANGE: RangeInclusive<f32> = 0.0..=0.1;
  pub const ENVIRONMENT_SIZE_RANGE: RangeInclusive<f32> = 1.0..=100.0;
  pub const ENVIRONMENT_DIFFUSION_RANGE: RangeInclusive<f32> = 0.0..=1.0;
  pub const AIR_ABSORPTION_HF_RANGE: RangeInclusive<f32> = -100.0..=0.0;

  /// Creates a preset of the EAX defaults named `name`, as `SoundEnvironment_LIB::Append` does without a parent.
  pub fn new(name: &str) -> Self {
    Self {
      name: name.to_owned(),
      ..Self::default()
    }
  }

  /// Reads a preset from its chunk, `CSoundRender_Environment::load`.
  ///
  /// The engine reads a version above 4 as version 4. It is refused here, because writing it back would change its
  /// version; no shipped library has one.
  ///
  /// # Errors
  ///
  /// Returns an error when the chunk does not hold a preset of a supported version.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let version: u32 = reader.read_u32()?;

    if !Self::SUPPORTED_VERSIONS.contains(&version) {
      return Err(XrfError::unsupported(format!(
        "Unexpected sound environment version {version} on read, only versions {:?} are implemented",
        Self::SUPPORTED_VERSIONS
      )));
    }

    Ok(Self {
      name: reader.read_w1251_string()?,
      room: reader.read_f32()?,
      room_hf: reader.read_f32()?,
      room_rolloff_factor: reader.read_f32()?,
      decay_time: reader.read_f32()?,
      decay_hf_ratio: reader.read_f32()?,
      reflections: reader.read_f32()?,
      reflections_delay: reader.read_f32()?,
      reverb: reader.read_f32()?,
      reverb_delay: reader.read_f32()?,
      environment_size: reader.read_f32()?,
      environment_diffusion: reader.read_f32()?,
      air_absorption_hf: reader.read_f32()?,
      environment: if version >= Self::ENVIRONMENT_VERSION {
        Some(EaxEnvironment::from(reader.read_u32()?))
      } else {
        None
      },
    })
  }

  /// Writes the preset in its own version. The engine's `save` always writes version 4; call [`Self::normalize`] first
  /// to match it.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(self.get_version())?;
    writer.write_w1251_string(&self.name)?;

    for value in self.get_parameters() {
      writer.write_f32(value)?;
    }

    if let Some(environment) = self.environment {
      writer.write_u32(environment.into())?;
    }

    Ok(())
  }

  /// Returns the preset's version: 4 when it stores a room, otherwise 3.
  pub const fn get_version(&self) -> u32 {
    if self.environment.is_some() {
      Self::ENVIRONMENT_VERSION
    } else {
      Self::MINIMUM_VERSION
    }
  }

  /// Makes the preset version 4, as `CSoundRender_Environment::save` writes it. A version 3 preset gets
  /// [`EaxEnvironment::Generic`], the room the engine leaves it at.
  pub fn normalize(&mut self) {
    self.environment.get_or_insert_default();
  }

  /// Resets the preset to the EAX listener defaults and the generic room, keeping its name, as
  /// `CSoundRender_Environment::set_default` does.
  pub fn set_default(&mut self) {
    *self = Self {
      name: std::mem::take(&mut self.name),
      ..Self::default()
    };
  }

  /// Resets the preset to the defaults with a silent room effect, which adds no reverb, as
  /// `CSoundRender_Environment::set_identity` does. The engine plays it wherever a level marks no environment.
  pub fn set_identity(&mut self) {
    self.set_default();
    self.room = *Self::ROOM_RANGE.start();
    self.clamp();
  }

  /// Clamps every parameter to the range EAX accepts, as `CSoundRender_Environment::clamp` does. The SDK's environment
  /// editor offers the same ranges.
  pub fn clamp(&mut self) {
    let ranges: [RangeInclusive<f32>; 12] = Self::get_parameter_ranges();

    for (value, range) in self.get_parameters_mut().into_iter().zip(ranges) {
      *value = value.clamp(*range.start(), *range.end());
    }
  }

  /// Returns this preset with its parameters moved by `factor` towards those of `to` and clamped, as
  /// `CSoundRender_Environment::lerp` does. The name and room stay.
  ///
  /// The engine moves the listener's and each emitter's environment this way every frame, with the frame time as
  /// `factor`.
  pub fn lerp(&self, to: &Self, factor: f32) -> Self {
    let mut blended: Self = self.clone();

    for (value, to) in blended.get_parameters_mut().into_iter().zip(to.get_parameters()) {
      *value = (1.0 - factor) * *value + factor * to;
    }

    blended.clamp();
    blended
  }

  /// Returns the twelve reverb parameters in file order.
  pub const fn get_parameters(&self) -> [f32; 12] {
    [
      self.room,
      self.room_hf,
      self.room_rolloff_factor,
      self.decay_time,
      self.decay_hf_ratio,
      self.reflections,
      self.reflections_delay,
      self.reverb,
      self.reverb_delay,
      self.environment_size,
      self.environment_diffusion,
      self.air_absorption_hf,
    ]
  }

  /// Returns the range EAX accepts for each of [`Self::get_parameters`], in the same order.
  pub const fn get_parameter_ranges() -> [RangeInclusive<f32>; 12] {
    [
      Self::ROOM_RANGE,
      Self::ROOM_HF_RANGE,
      Self::ROOM_ROLLOFF_FACTOR_RANGE,
      Self::DECAY_TIME_RANGE,
      Self::DECAY_HF_RATIO_RANGE,
      Self::REFLECTIONS_RANGE,
      Self::REFLECTIONS_DELAY_RANGE,
      Self::REVERB_RANGE,
      Self::REVERB_DELAY_RANGE,
      Self::ENVIRONMENT_SIZE_RANGE,
      Self::ENVIRONMENT_DIFFUSION_RANGE,
      Self::AIR_ABSORPTION_HF_RANGE,
    ]
  }

  fn get_parameters_mut(&mut self) -> [&mut f32; 12] {
    [
      &mut self.room,
      &mut self.room_hf,
      &mut self.room_rolloff_factor,
      &mut self.decay_time,
      &mut self.decay_hf_ratio,
      &mut self.reflections,
      &mut self.reflections_delay,
      &mut self.reverb,
      &mut self.reverb_delay,
      &mut self.environment_size,
      &mut self.environment_diffusion,
      &mut self.air_absorption_hf,
    ]
  }
}

impl Default for SoundEnvironment {
  /// Returns what `CSoundRender_Environment`'s constructor makes: version 4 with the EAX listener defaults
  /// (`EAXLISTENER_DEFAULT*`) and no name.
  fn default() -> Self {
    Self {
      name: String::new(),
      room: -1000.0,
      room_hf: -100.0,
      room_rolloff_factor: 0.0,
      decay_time: 1.49,
      decay_hf_ratio: 0.83,
      reflections: -2602.0,
      reflections_delay: 0.007,
      reverb: 200.0,
      reverb_delay: 0.011,
      environment_size: 7.5,
      environment_diffusion: 1.0,
      air_absorption_hf: -5.0,
      environment: Some(EaxEnvironment::default()),
    }
  }
}
