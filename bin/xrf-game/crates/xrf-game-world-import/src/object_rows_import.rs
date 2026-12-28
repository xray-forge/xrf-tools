use xray_spawn::{AlifeObjectInherited, AlifeObjectTraderAbstract};
use xrf_game_objects::{
  ObjectAmmo, ObjectBox, ObjectCreature, ObjectItem, ObjectRows, ObjectSchedule, ObjectScheduleKind, ObjectTrader,
  ObjectVisual, ObjectWeapon,
};

/// Reader of spawn packets into the rows their objects start with.
pub(crate) struct ObjectRowsImport;

impl ObjectRowsImport {
  /// Trader flag of infinite ammo (`eTraderFlagInfiniteAmmo`).
  const INFINITE_AMMO_FLAG: u32 = 1;

  /// Returns the starting rows of the object that `inherited` tells of.
  pub(crate) fn read_rows(inherited: &AlifeObjectInherited) -> ObjectRows {
    ObjectRows {
      creature: inherited.get_creature().map(|creature| ObjectCreature {
        health: creature.health,
      }),
      visual: inherited.get_visual().and_then(ObjectVisual::of_name),
      ammo: match inherited {
        AlifeObjectInherited::CseAlifeItemAmmo(ammo) => Some(ObjectAmmo {
          rounds: ammo.update_ammo_left,
        }),
        _ => None,
      },
      // The engine takes a weapon's condition from its update packet, not its spawn packet.
      item: inherited.get_item().map(|item| ObjectItem {
        condition: inherited
          .get_weapon()
          .map_or(item.condition, |weapon| weapon.get_update_condition()),
      }),
      weapon: inherited.get_weapon().map(|weapon| ObjectWeapon {
        rounds: weapon.update_ammo_elapsed,
        ammo_type: weapon.update_ammo_type,
        addon_flags: weapon.update_addon_flags,
      }),
      inventory_box: match inherited {
        AlifeObjectInherited::CseAlifeInventoryBox(inventory_box) => Some(ObjectBox {
          can_take: inventory_box.can_take != 0,
          is_closed: inventory_box.is_closed != 0,
        }),
        _ => None,
      },
      trader: inherited.get_trader().map(Self::read_trader),
      schedule: ObjectScheduleKind::of_class(inherited.get_class()).map(|kind| ObjectSchedule {
        kind,
        direct_control: inherited
          .get_abstract()
          .is_some_and(|placed| placed.direct_control != 0),
        updated: None,
      }),
    }
  }

  pub(crate) fn read_trader(trader: &AlifeObjectTraderAbstract) -> ObjectTrader {
    let read_value = |value: u32| Some(value.cast_signed()).filter(|value| *value != ObjectTrader::NO_VALUE);

    ObjectTrader {
      profile: trader.character_profile.clone(),
      character: Some(trader.specific_character.clone()).filter(|character| !character.is_empty()),
      rank: read_value(trader.rank),
      reputation: read_value(trader.reputation),
      is_infinite_ammo: trader.trader_flags & Self::INFINITE_AMMO_FLAG != 0,
    }
  }
}
