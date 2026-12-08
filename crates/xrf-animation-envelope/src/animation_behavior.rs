use serde::{Deserialize, Serialize};

/// What an envelope does before its first key or after its last, `BEH_*` (`xrCore/Animation/Envelope.hpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "u8", into = "u8")]
pub enum AnimationBehavior {
  /// `BEH_RESET`: zero.
  Reset,
  /// `BEH_CONSTANT`: the nearest end key's value.
  Constant,
  /// `BEH_REPEAT`: the keyed span over again.
  Repeat,
  /// `BEH_OSCILLATE`: the keyed span forwards and back.
  Oscillate,
  /// `BEH_OFFSET`: the keyed span over again, shifted by its rise each time.
  Offset,
  /// `BEH_LINEAR`: on along the end key's tangent.
  Linear,
  /// A value the engine has no name for, kept as it was read so an envelope written back says what it said. The engine
  /// evaluates such an envelope as if the time fell inside its keys. A wide envelope's behaviour past a byte is kept by
  /// its low byte, which is all `CEnvelope::Save` writes of it, even where that byte names a behaviour.
  Unknown(u8),
}

impl Default for AnimationBehavior {
  /// `CEnvelope::CEnvelope` starts both ends at [`Self::Constant`].
  fn default() -> Self {
    Self::Constant
  }
}

impl AnimationBehavior {
  /// A behaviour as the wide layout stores it, an `int` (`CEnvelope::Load_1`): the engine evaluates a value past a byte
  /// as no behaviour it names, whatever its low byte.
  pub(crate) fn from_wide(raw: u32) -> Self {
    match u8::try_from(raw) {
      Ok(raw) => Self::from(raw),
      Err(_) => Self::Unknown((raw & 0xff) as u8),
    }
  }
}

impl From<u8> for AnimationBehavior {
  fn from(raw: u8) -> Self {
    match raw {
      0 => Self::Reset,
      1 => Self::Constant,
      2 => Self::Repeat,
      3 => Self::Oscillate,
      4 => Self::Offset,
      5 => Self::Linear,
      raw => Self::Unknown(raw),
    }
  }
}

impl From<AnimationBehavior> for u8 {
  fn from(behavior: AnimationBehavior) -> Self {
    match behavior {
      AnimationBehavior::Reset => 0,
      AnimationBehavior::Constant => 1,
      AnimationBehavior::Repeat => 2,
      AnimationBehavior::Oscillate => 3,
      AnimationBehavior::Offset => 4,
      AnimationBehavior::Linear => 5,
      AnimationBehavior::Unknown(raw) => raw,
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::animation_behavior::AnimationBehavior;

  #[test]
  fn each_named_behavior_is_stored_as_the_number_the_engine_gives_it() {
    let named: [AnimationBehavior; 6] = [
      AnimationBehavior::Reset,
      AnimationBehavior::Constant,
      AnimationBehavior::Repeat,
      AnimationBehavior::Oscillate,
      AnimationBehavior::Offset,
      AnimationBehavior::Linear,
    ];

    for (raw, behavior) in (0_u8..).zip(named) {
      assert_eq!(AnimationBehavior::from(raw), behavior);
      assert_eq!(u8::from(behavior), raw);
    }
  }

  #[test]
  fn a_behavior_the_engine_does_not_name_keeps_its_number() {
    assert_eq!(AnimationBehavior::from(9), AnimationBehavior::Unknown(9));
    assert_eq!(u8::from(AnimationBehavior::Unknown(9)), 9);
  }

  #[test]
  fn a_wide_behavior_past_a_byte_is_none_the_engine_names_and_keeps_its_low_byte() {
    assert_eq!(AnimationBehavior::from_wide(2), AnimationBehavior::Repeat);
    assert_eq!(AnimationBehavior::from_wide(0x105), AnimationBehavior::Unknown(5));
    assert_eq!(u8::from(AnimationBehavior::from_wide(0x105)), 5);
  }
}
