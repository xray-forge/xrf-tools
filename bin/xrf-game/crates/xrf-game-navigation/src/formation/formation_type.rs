use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::formation::formation_offset::FormationOffset;

/// Formation of a squad's followers around their commander, a table of slot offsets in follower order, from X-Ray's
/// `xr_patrol`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, StateSerialize)]
pub enum FormationType {
  /// File behind the commander on alternating sides, each slot 1.2 m further back.
  #[state(tag = 0)]
  #[default]
  Back,
}

impl FormationType {
  /// Slots of [`Self::Back`], a little to either side of straight behind.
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

  /// Returns the slot offsets in follower order.
  pub fn get_offsets(self) -> &'static [FormationOffset] {
    match self {
      Self::Back => &Self::BACK,
    }
  }

  /// Returns the offset of slot `index`, or `None` past the last slot.
  pub fn get_offset(self, index: u8) -> Option<&'static FormationOffset> {
    self.get_offsets().get(usize::from(index))
  }
}
