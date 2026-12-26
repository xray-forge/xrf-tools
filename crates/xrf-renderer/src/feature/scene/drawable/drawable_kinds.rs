use crate::feature::scene::drawable::drawable_kind::DrawableKind;

/// Set of drawable kinds, such as those whose casters a shadow holds.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct DrawableKinds(u8);

impl DrawableKinds {
  /// Returns this set with `kind` added.
  pub(crate) fn with(self, kind: DrawableKind) -> Self {
    Self(self.0 | Self::get_bit(kind))
  }

  pub(crate) fn has(self, kind: DrawableKind) -> bool {
    self.0 & Self::get_bit(kind) != 0
  }

  pub(crate) fn is_empty(self) -> bool {
    self.0 == 0
  }

  fn get_bit(kind: DrawableKind) -> u8 {
    1 << kind as u8
  }
}

impl FromIterator<DrawableKind> for DrawableKinds {
  fn from_iter<I: IntoIterator<Item = DrawableKind>>(kinds: I) -> Self {
    kinds.into_iter().fold(Self::default(), Self::with)
  }
}
