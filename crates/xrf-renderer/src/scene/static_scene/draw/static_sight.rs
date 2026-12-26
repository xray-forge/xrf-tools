use std::ops::{BitOr, BitOrAssign};

use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::surface::static_surface_pass::StaticSurfacePass;

/// Parts of the scene a view may see, one bit each: the surface passes by index, then the water and the translucent
/// surfaces.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct StaticSight(u32);

impl StaticSight {
  const WATER: u32 = 1 << StaticSurfacePass::COUNT;
  const TRANSLUCENT: u32 = Self::WATER << 1;

  /// Every part; a search can stop once it has this.
  pub(crate) const ALL: Self = Self(Self::TRANSLUCENT | (Self::TRANSLUCENT - 1));

  /// Returns the parts a slot of `class` with surface `passes` (`StaticSurfacePass::mask_of`) brings into sight.
  pub(crate) fn of(class: StaticClass, passes: u32) -> Self {
    let class: u32 = match class {
      StaticClass::Water => Self::WATER,
      class if class.is_translucent() => Self::TRANSLUCENT,
      _ => 0,
    };

    Self(passes | class)
  }

  pub(crate) fn is_empty(self) -> bool {
    self.0 == 0
  }

  pub(crate) fn is_water(self) -> bool {
    self.0 & Self::WATER != 0
  }

  pub(crate) fn is_translucent(self) -> bool {
    self.0 & Self::TRANSLUCENT != 0
  }

  pub(crate) fn has_pass(self, pass: StaticSurfacePass) -> bool {
    self.0 & (1 << pass.get_index()) != 0
  }
}

impl BitOr for StaticSight {
  type Output = Self;

  fn bitor(self, other: Self) -> Self {
    Self(self.0 | other.0)
  }
}

impl BitOrAssign for StaticSight {
  fn bitor_assign(&mut self, other: Self) {
    self.0 |= other.0;
  }
}
