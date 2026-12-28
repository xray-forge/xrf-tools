use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, NamedFlag, XrayRead, XrayWrite};
use xrf_error::XrfResult;
use xrf_math::Vector3d;

/// One local override of the level's weather, `CEnvModifier` (`xrEngine/Environment_misc.cpp`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelEnvModifier {
  pub position: Vector3d<f32>,
  pub radius: f32,
  pub power: f32,
  pub far_plane: f32,
  pub fog_color: Vector3d<f32>,
  pub fog_density: f32,
  pub ambient: Vector3d<f32>,
  pub sky_color: Vector3d<f32>,
  pub hemi_color: Vector3d<f32>,
  /// Flags of the values the engine mixes in. Absent below version `0x0016`, where the engine mixes in all of them
  /// (`use_flags.one()`).
  pub use_flags: Option<u16>,
}

impl LevelEnvModifier {
  /// Bytes a modifier occupies before the flag word of version `0x0016`.
  pub const SERIALIZED_SIZE: u64 = 12 + 4 + 4 + 4 + 12 + 4 + 12 + 12 + 12;

  /// Names of the flag word's bits, `EEnvModUsedParams` (`Common/LevelGameDef.h`).
  const PARAMETERS: [NamedFlag; 6] = [
    NamedFlag::new(1 << 0, "view distance"),
    NamedFlag::new(1 << 1, "fog colour"),
    NamedFlag::new(1 << 2, "fog density"),
    NamedFlag::new(1 << 3, "ambient colour"),
    NamedFlag::new(1 << 4, "sky colour"),
    NamedFlag::new(1 << 5, "hemi colour"),
  ];

  /// Version that added the flag word.
  pub const FLAGS_VERSION: u32 = 0x0016;

  /// Reads one modifier, `CEnvModifier::load`, laid out as the file's `version` says.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload ends inside the record.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>, version: u32) -> XrfResult<Self> {
    Ok(Self {
      position: reader.read_xr()?,
      radius: reader.read_f32()?,
      power: reader.read_f32()?,
      far_plane: reader.read_f32()?,
      fog_color: reader.read_xr()?,
      fog_density: reader.read_f32()?,
      ambient: reader.read_xr()?,
      sky_color: reader.read_xr()?,
      hemi_color: reader.read_xr()?,
      use_flags: if version >= Self::FLAGS_VERSION {
        Some(reader.read_u16()?)
      } else {
        None
      },
    })
  }

  /// Writes one modifier.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_xr(&self.position)?;
    writer.write_f32(self.radius)?;
    writer.write_f32(self.power)?;
    writer.write_f32(self.far_plane)?;
    writer.write_xr(&self.fog_color)?;
    writer.write_f32(self.fog_density)?;
    writer.write_xr(&self.ambient)?;
    writer.write_xr(&self.sky_color)?;
    writer.write_xr(&self.hemi_color)?;

    if let Some(flags) = self.use_flags {
      writer.write_u16(flags)?;
    }

    Ok(())
  }

  /// Returns the names of the values this modifier mixes in, all of them when it has no flag word.
  pub fn get_used_parameters(&self) -> Vec<&'static str> {
    NamedFlag::list_set_names(&Self::PARAMETERS, u32::from(self.use_flags.unwrap_or(u16::MAX)))
  }
}
