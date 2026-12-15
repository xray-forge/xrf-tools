use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectId, ObjectRegistry, ObjectWeapon};
use xrf_game_weapons::{WeaponConfig, WeaponHand, WeaponHolder, Weapons};

use crate::model::game_model_key::GameModelKey;
use crate::model::weapon::game_weapon_model::GameWeaponModel;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// Subscribed read of the player's drawn firearm for the HUD; `None` with no firearm drawn. Keyed by the weapon, ammo
/// and holding tables, the firearm in hand, read straight as the holder's row changes whenever its aim or dispersion
/// does, its own row and the places of what the player holds, whose boxes it counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameWeaponModelRead;

impl LoopModelRead<GameState> for GameWeaponModelRead {
  type Model = Option<GameWeaponModel>;
  type Key = GameModelKey;

  fn find_key(&self, state: &GameState) -> GameModelKey {
    let objects: &ObjectRegistry = &state.world.objects;
    let stores: &GameStores = &state.world.stores;
    let player: ObjectId = state.world.player;
    let item: Option<ObjectId> = stores
      .weapons
      .holders
      .get(player)
      .and_then(|holder| holder.hand.as_ref())
      .map(|hand| hand.item);

    GameModelKey::new(
      vec![
        objects.get_weapons().get_stamp(),
        objects.get_ammo().get_stamp(),
        objects.get_children_stamp(),
      ],
      std::iter::once(item.and_then(|item| stores.weapons.items.get_changed_tick(item)))
        .chain(
          objects
            .get_children(player)
            .iter()
            .map(|child| stores.inventory.places.get_changed_tick(*child)),
        )
        .collect(),
      state.progress.time.get_tick(),
    )
    .with_values(item.into_iter().map(ObjectId::get_raw).collect())
  }

  fn build(&self, state: &GameState) -> Option<GameWeaponModel> {
    let objects: &ObjectRegistry = &state.world.objects;
    let holder: &WeaponHolder = state.world.stores.weapons.holders.get(state.world.player)?;
    let hand: &WeaponHand = holder.hand.as_ref()?;
    let config: Option<&WeaponConfig> = state.static_data.weapons.get(&hand.section);
    let row: Option<&ObjectWeapon> = objects.get_weapons().get(hand.item);
    let ammo: Option<String> = config
      .zip(row)
      .and_then(|(config, row)| config.ammo_classes.get(usize::from(row.ammo_type)).cloned());
    let fire_mode: Option<i8> = config.filter(|config| !config.fire_modes.is_empty()).map(|config| {
      let mode: u8 = state
        .world
        .stores
        .weapons
        .items
        .get(hand.item)
        .map_or_else(|| config.get_start_fire_mode(), |item| item.fire_mode);

      config.get_queue_size(mode)
    });

    Some(GameWeaponModel {
      rounds: row.map_or(0, |row| row.rounds),
      magazine_size: config.map_or(0, |config| config.magazine_size),
      carried: ammo.as_deref().map_or(0, |section| {
        let items: Vec<ObjectId> = state
          .get_inventory()
          .list(objects, state.world.player)
          .into_iter()
          .map(|(item, _)| item)
          .collect();

        Weapons::count_carried(objects, &items, section)
      }),
      ammo,
      fire_mode,
    })
  }
}
