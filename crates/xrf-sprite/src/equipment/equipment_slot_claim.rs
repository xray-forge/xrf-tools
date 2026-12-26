use serde::Serialize;
use xrf_item::ItemIcon;
use xrf_ltx::Section;

/// Strength of a section's claim to its slot.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EquipmentSlotClaim {
  /// The section resolves `$inventory_icon = true`, so the packing tools act on it.
  Declared,
  /// The section positions itself on the grid but declares no icon of its own.
  Probable,
}

impl EquipmentSlotClaim {
  /// Returns the claim of a section, or `None` for an explicit `$inventory_icon = false`, which opts out of having an
  /// icon.
  pub(crate) fn of_section(section: &Section) -> Option<Self> {
    match ItemIcon::read_claim(section) {
      Some(true) => Some(Self::Declared),
      Some(false) => None,
      None => Some(Self::Probable),
    }
  }
}
