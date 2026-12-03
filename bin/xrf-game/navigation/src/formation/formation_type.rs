use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::formation::formation_offset::FormationOffset;

/// Shape a squad's followers keep around their commander, each a table of slot offsets in follower order.
/// xray16: `xr_patrol` formations.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormationType {
  /// A file behind the commander, alternating sides, 1.2 m further back each slot.
  #[default]
  Back,
}

impl FormationType {
  /// Slots of [`Self::Back`]: a little to either side of straight behind, 1.2 m apart.
  const BACK: [FormationOffset; 6] = [
    FormationOffset {
      direction: Vec3::new(0.3, 0.0, -1.0),
      distance: 1.2,
    },
    FormationOffset {
      direction: Vec3::new(-0.3, 0.0, -1.0),
      distance: 2.4,
    },
    FormationOffset {
      direction: Vec3::new(0.3, 0.0, -1.0),
      distance: 3.6,
    },
    FormationOffset {
      direction: Vec3::new(-0.3, 0.0, -1.0),
      distance: 4.8,
    },
    FormationOffset {
      direction: Vec3::new(0.3, 0.0, -1.0),
      distance: 6.0,
    },
    FormationOffset {
      direction: Vec3::new(-0.3, 0.0, -1.0),
      distance: 7.2,
    },
  ];

  /// Returns its slot offsets in follower order.
  pub fn get_offsets(self) -> &'static [FormationOffset] {
    match self {
      Self::Back => &Self::BACK,
    }
  }

  /// Returns the offset of slot `index`; `None` past the last slot.
  pub fn get_offset(self, index: u8) -> Option<&'static FormationOffset> {
    self.get_offsets().get(usize::from(index))
  }
}

impl StateDigest for FormationType {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(match self {
      Self::Back => 0,
    });
  }
}
