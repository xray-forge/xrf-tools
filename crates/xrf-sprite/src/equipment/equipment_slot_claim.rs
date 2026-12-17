use serde::Serialize;
use xrf_item::ItemIcon;
use xrf_ltx::Section;

/// How strongly a section claims the slot it names.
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
  /// How a section claims its icon, or `None` when it has opted out of having one.
  ///
  /// An explicit `$inventory_icon = false` is a refusal, not a weaker claim: a section that has opted out of the packing
  /// tools has said something about its icon, and reporting it anyway would turn that statement into its opposite.
  pub(crate) fn of_section(section: &Section) -> Option<Self> {
    match ItemIcon::read_claim(section) {
      Some(true) => Some(Self::Declared),
      Some(false) => None,
      None => Some(Self::Probable),
    }
  }
}
