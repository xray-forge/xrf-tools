use xrf_collections::OrderedMap;
use xrf_game_contract::{SoundCue, SoundKind};
use xrf_game_effects::{EffectApplication, EffectId, Effects, EffectsContext};
use xrf_game_inventory::{InventoryMut, InventoryRefusal, ItemUse};
use xrf_game_objects::ObjectId;
use xrf_game_world::GameWorld;

use crate::phase::resolve_phase::ResolvePhase;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Makes every item use creatures are asked, in id order and each creature's in the order given, as
  /// `CInventory::Eat` makes one: checked again, as the item may have gone since it was asked, and put to the
  /// `inventory.use` guard by the inventory, then the item takes a use and the effects it names go on its user, their
  /// instant changes to health, stamina and wounds into the attribute changes the systems keeping those take, and the
  /// use and its sound are told.
  pub(crate) fn step_uses(&mut self, phase: &ResolvePhase, tick: u64) {
    let uses: OrderedMap<ObjectId, Vec<ObjectId>> = self.world.stores.take_requests(tick, |row| {
      (!row.items.is_empty()).then(|| std::mem::take(&mut row.items))
    });

    for (user, items) in uses {
      for item in items {
        if let Err(refusal) = self.make_use(phase, user, item, tick) {
          log::debug!("{user} does not use {item}: {refusal}");
        }
      }
    }
  }

  /// Makes `user`'s use of `item` at `tick`.
  ///
  /// # Errors
  ///
  /// Returns why the inventory refuses it, the guard's refusal among them.
  fn make_use(
    &mut self,
    phase: &ResolvePhase,
    user: ObjectId,
    item: ObjectId,
    tick: u64,
  ) -> Result<(), InventoryRefusal> {
    let Self {
      world: GameWorld { objects, stores, .. },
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
      tick,
    };
    let used: ItemUse = held.use_item(objects, &hooks.inventory, user, item)?;
    let put: Vec<EffectId> = static_data
      .items
      .get(&used.section)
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
        source: &used.section,
      },
      EffectsContext {
        definitions: &static_data.effects,
        registry: &static_data.attributes,
        active: effects,
        attributes,
        events: channels.effect_events.write(phase),
        changes: channels.attribute_changes.write(phase),
        tick,
      },
    );

    if let Some(sound) = &used.sound {
      channels.use_cues.write(phase).push(SoundCue {
        kind: SoundKind::ItemUse,
        reference: sound.clone(),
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
