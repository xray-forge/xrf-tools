use xrf_game_definition::DefinitionReference;
use xrf_game_inventory::{EquipTypeKind, WornShare};

use crate::read::inventory::game_slot_report::GameSlotReport;

/// Slots of an owner, as `inventory slots` shows them. `owner` is `None` when the read found none.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameSlotsReport {
  pub(crate) owner: Option<(u64, String)>,
  /// Slots in the order they fill.
  pub(crate) slots: Vec<GameSlotReport>,
}

impl GameSlotsReport {
  /// Describes the owner, then its slots, one per line.
  pub(crate) fn describe(&self) -> Result<Vec<String>, String> {
    let Some((id, name)) = &self.owner else {
      return Err(String::from(
        "No such inventory owner: give the id of a creature with an inventory, or of an item",
      ));
    };
    let names: usize = self.slots.iter().map(|slot| slot.name.len()).max().unwrap_or_default();
    let mut lines: Vec<String> = vec![match self.slots.len() {
      0 => format!("{name} ({id}) has no slots"),
      1 => format!("{name} ({id}) has one slot"),
      count => format!("{name} ({id}) has {count} slots"),
    }];

    lines.extend(self.slots.iter().map(|report| {
      let GameSlotReport {
        name,
        places,
        own_places,
        definition: slot,
      } = report;
      let mut parts: Vec<String> = vec![format!("{name:<names$}  {places}")];

      if places != own_places {
        parts.push(format!("{own_places} of its own"));
      }

      parts.push(format!("takes {}", Self::join(&slot.takes)));

      if !slot.fills_from.is_empty() {
        parts.push(format!("fills from {}", Self::join(&slot.fills_from)));
      }

      if slot.is_drawn {
        parts.push(String::from("drawn"));
      }

      if slot.is_kept_on_drop {
        parts.push(String::from("kept on drop"));
      }

      if slot.is_refilled {
        parts.push(String::from("refilled"));
      }

      if slot.is_quick_access {
        parts.push(String::from("quick access"));
      }

      if let Some(share) = slot.worn_share {
        parts.push(String::from(match share {
          WornShare::Full => "worn in full",
          WornShare::Condition => "worn by condition",
        }));
      }

      parts.join("  ")
    }));

    Ok(lines)
  }

  fn join(types: &[DefinitionReference<EquipTypeKind>]) -> String {
    types
      .iter()
      .map(DefinitionReference::get_name)
      .collect::<Vec<&str>>()
      .join(", ")
  }
}
