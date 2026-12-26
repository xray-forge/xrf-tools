use std::sync::LazyLock;

use serde::Serialize;
use xrf_game_definition::{DefinitionChoiceValue, DefinitionValue, DefinitionValueType};
use xrf_spawn::{AlifeClass, ClsId};
use xrf_text::EditDistance;

/// The class of the objects made of an item, written by its X-Ray name such as `WP_AK74`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ItemClass(ClsId);

impl ItemClass {
  pub(crate) fn new(class: ClsId) -> Self {
    Self(class)
  }

  pub fn get(&self) -> &ClsId {
    &self.0
  }

  pub(crate) fn get_alife_class(&self) -> AlifeClass {
    AlifeClass::from_cls_id(&self.0)
  }

  /// Every class that makes an inventory item.
  fn list() -> impl Iterator<Item = ClsId> {
    ClsId::all().filter(|class| AlifeClass::from_cls_id(class).is_inventory_item())
  }

  /// Returns what an item of `class` is, for the person choosing one.
  fn describe_class(class: &ClsId) -> &'static str {
    match AlifeClass::from_cls_id(class) {
      AlifeClass::CseAlifeItemAmmo => "Rounds, or a grenade a launcher fires",
      AlifeClass::CseAlifeItemArtefact => "An artefact",
      AlifeClass::CseAlifeItemBolt => "The bolt",
      AlifeClass::CseAlifeItemCustomOutfit => "An outfit",
      AlifeClass::CseAlifeItemDetector => "A detector of artefacts",
      AlifeClass::CseAlifeItemDocument => "A document",
      AlifeClass::CseAlifeItemExplosive => "A thing that can blow up",
      AlifeClass::CseAlifeItemGrenade => "A grenade thrown by hand",
      AlifeClass::CseAlifeItemHelmet => "A helmet",
      AlifeClass::CseAlifeItemPda => "A PDA",
      AlifeClass::CseAlifeItemTorch => "The torch",
      AlifeClass::CseAlifeItemWeapon => "A knife",
      AlifeClass::CseAlifeItemWeaponMagazined => "A weapon fed from a magazine, or binoculars",
      AlifeClass::CseAlifeItemWeaponMagazinedWGl => "A weapon fed from a magazine that may carry a grenade launcher",
      AlifeClass::CseAlifeItemWeaponShotgun => "A weapon loaded a round at a time",
      _ => "A plain item: food, a medkit, a scope, a quest thing",
    }
  }
}

impl DefinitionValue for ItemClass {
  fn describe() -> DefinitionValueType {
    static CHOICES: LazyLock<Vec<DefinitionChoiceValue>> = LazyLock::new(|| {
      ItemClass::list()
        .map(|class| DefinitionChoiceValue {
          name: class.get_class_name(),
          help: ItemClass::describe_class(&class),
        })
        .collect()
    });

    DefinitionValueType::Choice(&CHOICES)
  }

  /// Reads a class by its own name alone, never by another spelling X-Ray's configs know it by.
  fn parse(text: &str) -> Result<Self, String> {
    if let Some(class) = Self::list().find(|class| class.get_class_name() == text) {
      return Ok(Self(class));
    }

    let names: Vec<String> = Self::list().map(|class| String::from(class.get_class_name())).collect();
    // Another spelling names its class outright, which no edit distance would find.
    let closest: Option<String> = ClsId::from_class_name(text)
      .map(|class| String::from(class.get_class_name()))
      .filter(|name| names.contains(name))
      .or_else(|| EditDistance::find_closest(text, names.iter().map(String::as_str)).map(String::from));

    Err(match closest {
      Some(closest) => format!("'{text}' is no class of item; did you mean '{closest}'?"),
      None => format!("'{text}' is no class of item"),
    })
  }
}
