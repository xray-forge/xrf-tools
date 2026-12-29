use xray_spawn::{AlifeObject, AlifeObjectClimable, AlifeObjectInherited, AlifeObjectTraderAbstract, Shape};
use xrf_game_movement::LadderPart;
use xrf_game_objects::{
  ObjectBox, ObjectCreature, ObjectSchedule, ObjectScheduleKind, ObjectTrader, ObjectVisual, PlacementKey,
};
use xrf_game_state::PlacementParts;
use xrf_math::glam::Vec3;

use crate::item_import::ItemImport;
use crate::volume_import::VolumeImport;

/// Reader of spawn packets into the parts of their placements: which class has which.
pub(crate) struct PartImport;

impl PartImport {
  /// Trader flag of infinite ammo (`eTraderFlagInfiniteAmmo`).
  const INFINITE_AMMO_FLAG: u32 = 1;

  /// Adds the parts of `object`, placed under `key`, to `parts`. A ladder without a box is logged and gets none.
  pub(crate) fn add_parts(parts: &mut PlacementParts, key: &PlacementKey, object: &AlifeObject) {
    let inherited: &AlifeObjectInherited = &object.inherited;

    if let Some(volume) = VolumeImport::read_part(inherited) {
      parts.volumes.insert(key.clone(), volume);
    }

    if let Some(visual) = inherited.get_visual().and_then(ObjectVisual::of_name) {
      parts.visuals.insert(key.clone(), visual);
    }

    if let Some(item) = ItemImport::read_part(inherited) {
      parts.items.insert(key.clone(), item);
    }

    if let Some(creature) = inherited.get_creature() {
      parts.creatures.insert(
        key.clone(),
        ObjectCreature {
          health: creature.health,
        },
      );
    }

    if let Some(trader) = inherited.get_trader() {
      parts.traders.insert(key.clone(), Self::read_trader(trader));
    }

    if let Some(schedule) = Self::read_schedule(inherited) {
      parts.schedules.insert(key.clone(), schedule);
    }

    match inherited {
      AlifeObjectInherited::CseAlifeInventoryBox(inventory_box) => {
        parts.boxes.insert(
          key.clone(),
          ObjectBox {
            can_take: inventory_box.can_take != 0,
            is_closed: inventory_box.is_closed != 0,
          },
        );
      }
      AlifeObjectInherited::CseAlifeObjectClimable(climable) => match Self::read_ladder(climable) {
        Some(ladder) => {
          parts.ladders.insert(key.clone(), ladder);
        }
        None => log::warn!("Ladder '{}' left out: its climbable has no box", object.header.name),
      },
      AlifeObjectInherited::SeSmartTerrain(_) => {
        parts.smart_terrains.insert(key.clone());
      }
      AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) if lamp.is_spawned_on_r2() => {
        parts.lamps.insert(key.clone());
      }
      _ => {}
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

  fn read_schedule(inherited: &AlifeObjectInherited) -> Option<ObjectSchedule> {
    Some(ObjectSchedule {
      kind: ObjectScheduleKind::of_class(inherited.get_class())?,
      direct_control: inherited.get_abstract()?.direct_control != 0,
      updated: None,
    })
  }

  /// Returns the ladder in the first shape of `climable`; `None` when that is no box.
  fn read_ladder(climable: &AlifeObjectClimable) -> Option<LadderPart> {
    match climable.base.shape.first()? {
      // Diagonal of the box matrix, as `CClimableObject::net_Spawn` reads the half sizes.
      Shape::Box(sides) => Some(LadderPart {
        half_size: Vec3::new(sides.x_axis.x, sides.y_axis.y, sides.z_axis.z),
      }),
      Shape::Sphere(_) => None,
    }
  }
}
