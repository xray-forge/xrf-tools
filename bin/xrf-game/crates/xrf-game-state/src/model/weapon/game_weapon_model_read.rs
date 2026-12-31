use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{EntityName, ObjectId, ObjectMagazine, ObjectRegistry, ObjectWeapon};
use xrf_game_weapons::{WeaponAttack, WeaponConfig, WeaponHand, WeaponHolder, Weapons};

use crate::model::game_model_key::GameModelKey;
use crate::model::weapon::game_weapon_model::GameWeaponModel;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// Subscribed read of the player's drawn weapon; `None` without one.
///
/// Keyed by the magazine, ammo and holding tables, the weapon's row and the places of the player's items. The weapon
/// in hand and its attack are read directly, since the holder's row changes with every aim and dispersion change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameWeaponModelRead;

impl LoopModelRead<GameState> for GameWeaponModelRead {
  type Model = Option<GameWeaponModel>;
  type Key = GameModelKey;

  fn find_key(&self, state: &GameState) -> GameModelKey {
    let objects: &ObjectRegistry = &state.world.objects;
    let stores: &GameStores = &state.world.stores;
    let player: ObjectId = state.world.player;
    let hand: Option<&WeaponHand> = stores
      .weapons
      .holders
      .get(player)
      .and_then(|holder| holder.hand.as_ref());

    GameModelKey::new(
      vec![
        objects.get_weapons().get_stamp(),
        objects.get_secondary_weapons().get_stamp(),
        objects.get_ammo().get_stamp(),
        objects.get_children_stamp(),
      ],
      std::iter::once(hand.and_then(|hand| stores.weapons.items.get_changed_tick(hand.item)))
        .chain(
          objects
            .iter_carried(player)
            .map(|item| stores.inventory.places.get_changed_tick(item)),
        )
        .collect(),
      state.progress.time.get_tick(),
    )
    .with_values(
      hand
        .into_iter()
        .flat_map(|hand| {
          let magazine: ObjectMagazine = hand.get_magazine();

          [
            hand.item.get_raw(),
            magazine.item.get_raw(),
            u64::from(magazine.is_secondary),
          ]
        })
        .collect(),
    )
  }

  fn build(&self, state: &GameState) -> Option<GameWeaponModel> {
    let objects: &ObjectRegistry = &state.world.objects;
    let holder: &WeaponHolder = state.world.stores.weapons.holders.get(state.world.player)?;
    let hand: &WeaponHand = holder.hand.as_ref()?;
    let config: Option<&WeaponConfig> = state.static_data.weapons.find(&state.get_hand_config_key(hand));
    let row: ObjectWeapon = objects
      .get_magazine(hand.get_magazine())
      .copied()
      .unwrap_or(ObjectWeapon::NEW);
    let is_thrown: bool = config.is_some_and(|config| config.throw.is_some());
    let ammo: Option<EntityName> = if is_thrown {
      Some(hand.entity.clone())
    } else {
      config.and_then(|config| config.get_loaded_ammo(row.ammo_type).cloned())
    };
    let fire_mode: Option<i8> = config.filter(|config| config.is_gun()).map(|config| {
      let mode: u8 = state
        .world
        .stores
        .weapons
        .items
        .get(hand.item)
        .filter(|_| hand.attack == WeaponAttack::Primary)
        .map_or_else(|| config.get_start_fire_mode(), |item| item.fire_mode);

      config.get_queue_size(mode)
    });

    Some(GameWeaponModel {
      rounds: row.rounds,
      magazine_size: config.map_or(0, |config| config.magazine_size),
      carried: ammo.as_ref().map_or(0, |entity| {
        let items: Vec<ObjectId> = state
          .get_inventory()
          .list_ready(objects, state.world.player)
          .into_iter()
          .map(|(item, _)| item)
          .collect();

        if is_thrown {
          let count: usize = items
            .iter()
            .filter(|item| objects.get_entity(**item) == Some(entity))
            .count();

          u32::try_from(count).unwrap_or(u32::MAX)
        } else {
          Weapons::count_carried(objects, &items, entity)
        }
      }),
      ammo,
      fire_mode,
    })
  }
}
