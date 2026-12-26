use crate::details::level_details_file::LevelDetailsFile;
use crate::details::level_details_light::LevelDetailsLight;
use crate::details::level_details_slot::LevelDetailsSlot;

/// Compares two detail grids by their planted objects and light.
pub struct LevelDetailsComparer;

impl LevelDetailsComparer {
  /// Share of planted slots whose light may differ by more than [`Self::LIGHT_STEPS`], from the rounding of the sky's
  /// rays.
  const LIGHT_SHARE: f64 = 0.01;

  /// Steps, of 16, a light value may differ by.
  const LIGHT_STEPS: u8 = 1;

  /// Describes how `details` differ from `reference`, with nothing for differences the game does not notice.
  pub fn list_differences(details: &LevelDetailsFile, reference: &LevelDetailsFile) -> Vec<String> {
    if details.header != reference.header || details.slots.len() != reference.slots.len() {
      return vec![String::from(
        "its grid covers other ground or its library holds another count of objects",
      )];
    }

    let mut differences: Vec<String> = Vec::new();
    let objects: usize = details
      .objects
      .iter()
      .zip(&reference.objects)
      .filter(|(object, other)| object != other)
      .count();

    if objects > 0 {
      differences.push(format!("{objects} of its objects are others"));
    }

    let (mut planted, mut replanted, mut relit) = (0usize, 0usize, 0usize);

    for (slot, other) in details.slots.iter().zip(&reference.slots) {
      planted += usize::from(LevelDetailsSlot::of(other).is_planted());

      if Self::unlit(slot) != Self::unlit(other) {
        replanted += 1;
      } else if LevelDetailsSlot::of(other).is_planted()
        && !Self::is_lit_alike(LevelDetailsSlot::get_light(slot), LevelDetailsSlot::get_light(other))
      {
        relit += 1;
      }
    }

    if replanted > 0 {
      differences.push(format!("{replanted} of {} slots plant otherwise", details.slots.len()));
    }

    if relit as f64 > planted as f64 * Self::LIGHT_SHARE {
      differences.push(format!("{relit} of {planted} planted slots are lit otherwise"));
    }

    differences
  }

  fn unlit(slot: &[u32; LevelDetailsSlot::WORDS]) -> [u32; LevelDetailsSlot::WORDS] {
    LevelDetailsSlot::with_light(*slot, LevelDetailsLight::UNLIT)
  }

  fn is_lit_alike(light: LevelDetailsLight, other: LevelDetailsLight) -> bool {
    light
      .get_values()
      .into_iter()
      .zip(other.get_values())
      .all(|(value, other)| value.abs_diff(other) <= Self::LIGHT_STEPS)
  }
}
