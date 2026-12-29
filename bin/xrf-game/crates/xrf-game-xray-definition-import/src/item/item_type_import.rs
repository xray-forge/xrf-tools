use xray_spawn::{AlifeClass, ClsId};
use xrf_game_contract::ItemType;

use crate::weapon::weapon_kind_import::WeaponKindImport;

/// Import of an item's type from X-Ray's class.
pub(crate) struct ItemTypeImport;

impl ItemTypeImport {
  /// Returns the type of items of `class`. A class the game treats in no way of its own gives a miscellaneous item.
  pub(crate) fn read(class: &ClsId) -> ItemType {
    match class {
      ClsId::WpKnife => return ItemType::Knife,
      ClsId::WpBinoc => return ItemType::Binoculars,
      ClsId::WpScope | ClsId::WpSilen | ClsId::WpGLaun => return ItemType::WeaponAddon,
      ClsId::SFood => return ItemType::Consumable,
      _ if WeaponKindImport::read(class).is_some() => return ItemType::Firearm,
      _ => {}
    }

    match AlifeClass::from_cls_id(class) {
      AlifeClass::CseAlifeItemAmmo => ItemType::Ammo,
      AlifeClass::CseAlifeItemArtefact => ItemType::Artefact,
      AlifeClass::CseAlifeItemBolt => ItemType::Bolt,
      AlifeClass::CseAlifeItemCustomOutfit => ItemType::Outfit,
      AlifeClass::CseAlifeItemDetector => ItemType::Detector,
      AlifeClass::CseAlifeItemGrenade => ItemType::Grenade,
      AlifeClass::CseAlifeItemHelmet => ItemType::Helmet,
      alife_class if alife_class.is_weapon() => ItemType::Launcher,
      _ => ItemType::Miscellaneous,
    }
  }
}
