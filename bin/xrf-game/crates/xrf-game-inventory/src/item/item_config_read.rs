use xrf_game_config::ConfigReader;
use xrf_game_objects::ObjectVisual;
use xrf_spawn::AlifeClass;

use crate::inventory::inventory_config::InventoryConfig;
use crate::item::item_config::ItemConfig;

impl ItemConfig {
  /// The least share of stamina worn gear leaves, `EPS` in `CCustomOutfit::Load`.
  const LEAST_POWER_LOSS: f32 = 0.0001;

  /// Reads an item of `class` from its section as `CInventoryItem::Load` does, with the visual `CSE_ALifeItem` takes
  /// from it, then what its class adds: an ammo box's size (`CWeaponAmmo`), an outfit's belt and room
  /// (`CCustomOutfit`), a backpack's room (`CBackpack`), an artefact's room (`CArtefact`), and worn gear's stamina
  /// share. Keys X-Ray reads unconditionally are issues when missing and keep the default.
  pub fn read(section: &mut ConfigReader<'_, '_>, class: AlifeClass) -> Self {
    let defaults: Self = Self::default();
    let slot: Option<u8> = match section.require::<i32>("slot") {
      None | Some(-1) => None,
      Some(slot) => match u8::try_from(slot + 1) {
        Ok(slot) if slot > 0 => Some(slot),
        _ => {
          section.push_key("slot", format!("{slot} is no slot: give -1 for none or a slot from 0"));

          None
        }
      },
    };
    let is_belt: bool = section.read_or("belt", false);
    let mut config: Self = Self {
      visual: section
        .read::<String>("visual")
        .and_then(|visual| ObjectVisual::of_name(&visual)),
      weight: section.require_or("inv_weight", defaults.weight),
      cost: section.require_or("cost", defaults.cost),
      slot,
      is_belt,
      is_ruck_default: if slot.is_some() || is_belt {
        section.require_or("default_to_ruck", defaults.is_ruck_default)
      } else {
        defaults.is_ruck_default
      },
      can_take: section.read_or("can_take", defaults.can_take),
      can_trade: section.read_or("can_trade", defaults.can_trade),
      is_quest: section.read_or("quest_item", defaults.is_quest),
      ammo_classes: section.read_names("ammo_class"),
      ..defaults
    };

    match class {
      AlifeClass::CseAlifeItemAmmo => {
        config.box_size = section
          .require::<u32>("box_size")
          .map(|size| u16::try_from(size).unwrap_or(u16::MAX));
      }
      AlifeClass::CseAlifeItemCustomOutfit => {
        config.extra_weight = section.require_or("additional_inventory_weight", 0.0);
        config.extra_weight_npc = section.require_or("additional_inventory_weight2", 0.0);
        config.belt_width = section.read_or("artefact_count", 0);
        config.is_helmet_allowed = section.read_or("helmet_avaliable", true);
        config.is_backpack_allowed = section.read_or("backpack_avaliable", true);
        config.power_loss = Some(Self::read_power_loss(section));
      }
      AlifeClass::CseAlifeItemArtefact => {
        config.extra_weight = section.require_or("additional_inventory_weight", 0.0);
      }
      _ if config.slot == Some(InventoryConfig::BACKPACK_SLOT) => {
        config.extra_weight = section.require_or("additional_inventory_weight", 0.0);
        config.extra_weight_npc = section.require_or("additional_inventory_weight2", 0.0);
        config.power_loss = Some(Self::read_power_loss(section));
      }
      _ if config.slot == Some(InventoryConfig::HELMET_SLOT) => {
        config.power_loss = Some(Self::read_power_loss(section));
      }
      _ => {}
    }

    config
  }

  /// Worn gear's `power_loss` as `CCustomOutfit`, `CHelmet` and `CBackpack` read it, `1` where missing, kept from
  /// zero.
  fn read_power_loss(section: &mut ConfigReader<'_, '_>) -> f32 {
    section
      .read_or("power_loss", 1.0_f32)
      .clamp(Self::LEAST_POWER_LOSS, 1.0)
  }
}
