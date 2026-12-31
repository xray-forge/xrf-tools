use xrf_collections::OrderedMap;
use xrf_game_contract::{SoundCue, SoundKind, SoundReference};
use xrf_game_effects::{EffectApplication, EffectId, EffectSource, Effects, EffectsContext};
use xrf_game_inventory::{InventoryMut, InventoryRefusal, ItemUse};
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_game_world::GameWorld;

use crate::phase::resolve_phase::ResolvePhase;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Makes every requested item use, in id order and then in request order, as `CInventory::Eat` does.
  ///
  /// The inventory checks each use again, since the item may be gone, and asks the `inventory.use` guard. The item then
  /// loses a use, its effects start on the user, and the use and its sound are reported. Instant changes to health,
  /// stamina and wounds go to the systems that keep those attributes.
  pub(crate) fn step_uses(&mut self, phase: &ResolvePhase, time: &LoopTime) {
    let uses: OrderedMap<ObjectId, Vec<ObjectId>> = self.world.stores.take_requests(time.tick, |row| {
      (!row.items.is_empty()).then(|| std::mem::take(&mut row.items))
    });

    for (user, items) in uses {
      for item in items {
        if let Err(refusal) = self.make_use(phase, user, item, time) {
          log::debug!("{user} does not use {item}: {refusal}");
        }
      }
    }
  }

  /// Makes `user`'s use of `item` at the tick of `time`.
  ///
  /// # Errors
  ///
  /// Returns the inventory's refusal, including the guard's.
  fn make_use(
    &mut self,
    phase: &ResolvePhase,
    user: ObjectId,
    item: ObjectId,
    time: &LoopTime,
  ) -> Result<(), InventoryRefusal> {
    let Self {
      world: GameWorld { objects, stores, .. },
      progress,
      static_data,
      hooks,
      channels,
      ..
    } = self;
    let GameStores {
      inventory,
      effects,
      attributes,
      ..
    } = stores;
    let mut held: InventoryMut<'_> = InventoryMut {
      config: &static_data.inventory,
      items: &static_data.items,
      stores: inventory,
      tick: time.tick,
    };
    let used: ItemUse = held.use_item(objects, &hooks.inventory, user, item)?;
    let put: Vec<EffectId> = static_data
      .items
      .get(&used.entity)
      .and_then(|definition| definition.usage.as_ref())
      .map(|usage| &usage.effects[..])
      .unwrap_or_default()
      .iter()
      .filter_map(|effect| static_data.effects.find(effect.get_name()))
      .collect();

    Effects::apply(
      EffectApplication {
        target: user,
        effects: &put,
        source: &EffectSource::Item {
          item,
          entity: used.entity.clone(),
        },
      },
      channels.attribute_changes.write(phase),
      EffectsContext {
        definitions: &static_data.effects,
        registry: &static_data.attributes,
        active: effects,
        attributes,
        events: channels.effect_events.write(phase),
        time: progress.time.get_effect_time(time),
      },
    );

    if let Some(sound) = &used.sound {
      channels.use_cues.write(phase).push(SoundCue {
        kind: SoundKind::ItemUse,
        reference: SoundReference::Definition(String::from(sound.get_name())),
        object: user,
        position: objects
          .get_records()
          .get(user)
          .map(|record| record.position)
          .unwrap_or_default(),
        volume: 1.0,
      });
    }

    channels.item_uses.write(phase).push(used);

    Ok(())
  }
}
