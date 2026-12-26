use xrf_math::glam::Vec4;
use xrf_renderer_contract::StaticModelMobility;
use xrf_renderer_core::ShaderStruct;

/// A place of a listed slot, culled on its own and drawn as the slot's clusters.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Row")]
pub(crate) struct StaticRow {
  /// Bounding sphere in renderer space; a negative radius means none.
  pub sphere: Vec4,
  pub place: u32,
  pub slot: u32,
  /// Impostor whose level of detail decides whether the row draws, or [`StaticRow::NO_LOD`].
  pub lod: u32,
  /// Packed `band | bands << 4 | windows << 8`: progressive band, the mesh's band count and its shared windows. May
  /// also hold [`StaticRow::MOVABLE`] and [`StaticRow::FIRST_PERSON`].
  pub band: u32,
}

impl StaticRow {
  pub(crate) const NO_LOD: u32 = u32::MAX;

  /// Bit of a movable row in the band word, above the sixteen window bits. Kept shadow culls skip such rows, and the
  /// movable cull keeps only them.
  pub(crate) const MOVABLE: u32 = 1 << 24;

  /// Bit of a first-person row in the band word. Its sphere is in the eye's space, so it is drawn whole, never culled
  /// or occluded, and casts no shadow.
  pub(crate) const FIRST_PERSON: u32 = 1 << 25;

  /// Most slide windows a band word can count, in sixteen bits; a mesh with more is graded as if it had this many.
  pub(crate) const MAX_WINDOWS: u32 = 0xFFFF;

  /// Returns the band word bits for an object's mobility.
  pub(crate) const fn get_mobility_flags(mobility: StaticModelMobility) -> u32 {
    match mobility {
      StaticModelMobility::Static => 0,
      StaticModelMobility::Movable => Self::MOVABLE,
      StaticModelMobility::FirstPerson => Self::FIRST_PERSON,
    }
  }

  /// Packs a band and the mesh's band count, four bits each, and their shared windows, sixteen bits.
  pub(crate) const fn pack_band(band: u32, bands: u32, windows: u32) -> u32 {
    let windows: u32 = if windows > Self::MAX_WINDOWS {
      Self::MAX_WINDOWS
    } else {
      windows
    };

    (band & 0xF) | ((bands & 0xF) << 4) | (windows << 8)
  }
}
