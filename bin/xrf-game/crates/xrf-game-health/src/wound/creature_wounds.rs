use xrf_game_contract::DamageTypeId;
use xrf_game_serialization::StateSerialize;

use crate::wound::creature_wound::CreatureWound;

/// Open wounds of a creature, one for each bone in the order they opened, as the wound list of X-Ray's
/// `CEntityCondition`.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct CreatureWounds {
  wounds: Vec<CreatureWound>,
}

impl CreatureWounds {
  /// Greatest bleeding of a creature from all its wounds (`BleedingSpeed`).
  pub const MAX_BLEEDING: f32 = 10.0;

  /// Returns the open wounds in the order they opened.
  pub fn get_wounds(&self) -> &[CreatureWound] {
    &self.wounds
  }

  /// Returns whether no wound is open.
  pub fn is_empty(&self) -> bool {
    self.wounds.is_empty()
  }

  /// Widens the wound on `bone` by `size` of `damage_type`, or opens one there (`AddWound`).
  pub fn open(&mut self, bone: Option<&str>, damage_type: DamageTypeId, size: f32) {
    let index: usize = match self.wounds.iter().position(|wound| wound.bone.as_deref() == bone) {
      Some(index) => index,
      None => {
        self.wounds.push(CreatureWound::new(bone.map(String::from)));
        self.wounds.len() - 1
      }
    };

    self.wounds[index].open(damage_type, size);
  }

  /// Returns the bleeding of the creature (`BleedingSpeed`): the size of all wounds times `factor` (`bleed_speed_k`),
  /// from 0 to [`Self::MAX_BLEEDING`].
  pub fn get_bleeding(&self, factor: f32) -> f32 {
    // The fold starts at 0, because `sum` starts floats at -0.
    let size: f32 = self.wounds.iter().fold(0.0, |total, wound| total + wound.get_size());

    (size * factor).clamp(0.0, Self::MAX_BLEEDING)
  }

  /// Closes every wound by `amount`, and a damage type below `min_size` at once (`ChangeBleeding`). Removes the closed
  /// wounds (`UpdateWounds`).
  pub fn close(&mut self, amount: f32, min_size: f32) {
    for wound in &mut self.wounds {
      wound.close(amount, min_size);
    }

    self.wounds.retain(|wound| !wound.is_closed());
  }
}
