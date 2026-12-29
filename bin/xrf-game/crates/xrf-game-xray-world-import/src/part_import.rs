use xray_spawn::{AlifeObject, AlifeObjectClimable, AlifeObjectInherited, AlifeObjectTraderAbstract, Shape};
use xrf_game_movement::LadderPart;
use xrf_game_objects::{ObjectBox, ObjectCreature, ObjectTrader, ObjectVisual, PlacementKey};
use xrf_game_state::PlacementParts;
use xrf_math::glam::Vec3;

use crate::item_import::ItemImport;
use crate::volume_import::VolumeImport;

/// Reader of spawn packets into the parts of their placements: which class has which.
pub(crate) struct PartImport;

impl PartImport {
  /// Trader flag of infinite ammo (`eTraderFlagInfiniteAmmo`).
  const INFINITE_AMMO_FLAG: u32 = 1;

  /// Adds the parts of `object`, placed under `key`, to `parts`. A ladder without a box is logged and gets none, and a
  /// lamp that stands only in X-Ray's oldest renderer gets no model.
  pub(crate) fn add_parts(parts: &mut PlacementParts, key: &PlacementKey, object: &AlifeObject) {
    let inherited: &AlifeObjectInherited = &object.inherited;

    if let Some(volume) = VolumeImport::read_part(inherited) {
      parts.volumes.insert(key.clone(), volume);
    }

    let is_drawn: bool =
      !matches!(inherited, AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) if !lamp.is_spawned_on_r2());

    if is_drawn && let Some(visual) = inherited.get_visual().and_then(ObjectVisual::of_name) {
      parts.visuals.insert(key.clone(), visual);
    }

    if let Some(item) = ItemImport::read_part(&object.header.name, inherited) {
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

  /// Returns the ladder in the first shape of `climable`; `None` when that is no box.
  fn read_ladder(climable: &AlifeObjectClimable) -> Option<LadderPart> {
    match climable.base.shape.first()? {
      // Diagonal of the box matrix, which `CClimableObject::net_Spawn` takes as half the sides.
      Shape::Box(sides) => Some(LadderPart {
        size: Vec3::new(sides.x_axis.x, sides.y_axis.y, sides.z_axis.z) * 2.0,
      }),
      Shape::Sphere(_) => None,
    }
  }
}
