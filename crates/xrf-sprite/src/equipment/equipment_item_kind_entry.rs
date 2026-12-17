use serde::Serialize;

use crate::equipment::EquipmentItemKind;

/// Item kind table row: what every view calls a kind.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentItemKindEntry {
  pub kind: EquipmentItemKind,
  /// What its items are listed under.
  pub label: &'static str,
}

impl EquipmentItemKindEntry {
  const fn new(kind: EquipmentItemKind, label: &'static str) -> Self {
    Self { kind, label }
  }
}

/// Every item kind, in the order they are listed.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const EQUIPMENT_ITEM_KINDS: &[EquipmentItemKindEntry] = &[
  EquipmentItemKindEntry::new(EquipmentItemKind::Weapon, "Weapons"),
  EquipmentItemKindEntry::new(EquipmentItemKind::Addon, "Weapon addons"),
  EquipmentItemKindEntry::new(EquipmentItemKind::Ammo, "Ammo"),
  EquipmentItemKindEntry::new(EquipmentItemKind::Explosive, "Explosives"),
  EquipmentItemKindEntry::new(EquipmentItemKind::Outfit, "Outfits"),
  EquipmentItemKindEntry::new(EquipmentItemKind::Helmet, "Helmets"),
  EquipmentItemKindEntry::new(EquipmentItemKind::Artefact, "Artefacts"),
  EquipmentItemKindEntry::new(EquipmentItemKind::Device, "Devices"),
  EquipmentItemKindEntry::new(EquipmentItemKind::Consumable, "Food and medicine"),
  EquipmentItemKindEntry::new(EquipmentItemKind::Other, "Other"),
];
