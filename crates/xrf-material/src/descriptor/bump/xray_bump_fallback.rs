use crate::descriptor::XrayBumpNaming;

/// Texture `CRender::texture_load` binds in place of a missing bump texture (`Texture.cpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XrayBumpFallback {
  /// `ed\ed_dummy_bump`, a flat `normal.gloss` for a missing bump.
  DummyBump,
  /// `ed\ed_dummy_bump#`, a flat `normal_error.height` for a missing companion.
  DummyCompanion,
  /// `ed\ed_not_existing_texture`, for a missing name without the bump marker.
  NotExisting,
}

impl XrayBumpFallback {
  /// Returns the fallback of a bump named `reference`: the dummy bump for a name with the bump marker, or else the
  /// missing texture.
  pub fn for_bump(reference: &str) -> Self {
    Self::marked_or_missing(reference, Self::DummyBump)
  }

  /// Returns the fallback of a companion named `reference`.
  ///
  /// A companion's name is the bump's with `#` appended, so it has the marker whenever the bump does; `texture_load`
  /// tests `_bump#` before `_bump`.
  pub fn for_companion(reference: &str) -> Self {
    Self::marked_or_missing(reference, Self::DummyCompanion)
  }

  /// Returns `dummy` for a name with the bump marker, or else the missing texture.
  fn marked_or_missing(reference: &str, dummy: Self) -> Self {
    if XrayBumpNaming::carries_marker(reference) {
      dummy
    } else {
      Self::NotExisting
    }
  }

  /// Returns the fallback with this engine path, or `None` for any other reference.
  pub fn of_reference(reference: &str) -> Option<Self> {
    [Self::DummyBump, Self::DummyCompanion, Self::NotExisting]
      .into_iter()
      .find(|fallback| fallback.reference() == reference)
  }

  /// Returns the engine path without extension, spelled as the renderer spells it.
  pub const fn reference(self) -> &'static str {
    match self {
      Self::DummyBump => "ed\\ed_dummy_bump",
      Self::DummyCompanion => "ed\\ed_dummy_bump#",
      Self::NotExisting => "ed\\ed_not_existing_texture",
    }
  }

  /// Returns whether this is a flat dummy, with which the bump shader still runs at full cost.
  pub const fn is_dummy(self) -> bool {
    matches!(self, Self::DummyBump | Self::DummyCompanion)
  }
}
