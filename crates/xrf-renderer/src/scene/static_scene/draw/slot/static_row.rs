use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;

/// One place of a listed slot: culled on its own, then drawn as its slot's clusters.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Row")]
pub(crate) struct StaticRow {
  /// The place's sphere in renderer space; a negative radius is none.
  pub sphere: Vec4,
  pub place: u32,
  pub slot: u32,
  /// The impostor whose level of detail decides it, [`StaticRow::NO_LOD`] for none.
  pub lod: u32,
  /// Packed `band | bands << 4 | windows << 8`: progressive band, the mesh's band count and shared windows.
  /// [`StaticRow::MOVABLE`] is set for movable places, [`StaticRow::FIRST_PERSON`] for first-person ones.
  pub band: u32,
}

impl StaticRow {
  pub(crate) const NO_LOD: u32 = u32::MAX;

  /// Band word bit of a movable row, above the sixteen window bits. Kept shadow culls skip it, and the movable cull
  /// keeps only it.
  pub(crate) const MOVABLE: u32 = 1 << 24;

  /// Band word bit of a first-person row: drawn whole wherever the camera looks, never occluded, and cast into no
  /// shadow, since its sphere stands in the eye's space.
  pub(crate) const FIRST_PERSON: u32 = 1 << 25;

  /// The most slide windows a band word counts, its sixteen bits' worth; a mesh with more is graded as if it had
  /// these.
  pub(crate) const MAX_WINDOWS: u32 = 0xFFFF;

  /// The band word bits a spawned object's row sets by how it moves.
  pub(crate) const fn get_mobility_flags(mobility: StaticModelMobility) -> u32 {
    match mobility {
      StaticModelMobility::Static => 0,
      StaticModelMobility::Movable => Self::MOVABLE,
      StaticModelMobility::FirstPerson => Self::FIRST_PERSON,
    }
  }

  /// A progressive band, of the bands its mesh has, in four bits each, and the windows they share in sixteen.
  pub(crate) const fn pack_band(band: u32, bands: u32, windows: u32) -> u32 {
    let windows: u32 = if windows > Self::MAX_WINDOWS {
      Self::MAX_WINDOWS
    } else {
      windows
    };

    (band & 0xF) | ((bands & 0xF) << 4) | (windows << 8)
  }
}
