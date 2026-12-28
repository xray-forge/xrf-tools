use xray_spawn::{AlifeClass, ClsId};

/// File of items, one for each sort of class.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum ItemFile {
  Ammo,
  Artefacts,
  Consumables,
  Miscellaneous,
  Outfits,
  Weapons,
}

impl ItemFile {
  /// Returns the file for items of `class`.
  pub(crate) fn of_class(class: &ClsId) -> Self {
    let alife_class: AlifeClass = AlifeClass::from_cls_id(class);

    match (class, &alife_class) {
      (ClsId::SFood, _) => Self::Consumables,
      (ClsId::WpScope | ClsId::WpSilen | ClsId::WpGLaun, _) | (_, AlifeClass::CseAlifeItemGrenade) => Self::Weapons,
      (_, AlifeClass::CseAlifeItemAmmo) => Self::Ammo,
      (_, AlifeClass::CseAlifeItemArtefact) => Self::Artefacts,
      (_, AlifeClass::CseAlifeItemCustomOutfit | AlifeClass::CseAlifeItemHelmet) => Self::Outfits,
      _ if alife_class.is_weapon() => Self::Weapons,
      _ => Self::Miscellaneous,
    }
  }

  /// Returns the file's path under a tree's `definitions`.
  pub(crate) const fn get_path(self) -> &'static str {
    match self {
      Self::Ammo => "items/ammo.ltx",
      Self::Artefacts => "items/artefacts.ltx",
      Self::Consumables => "items/consumables.ltx",
      Self::Miscellaneous => "items/miscellaneous.ltx",
      Self::Outfits => "items/outfits.ltx",
      Self::Weapons => "items/weapons.ltx",
    }
  }
}
