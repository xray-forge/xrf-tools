use xrf_game_attributes::AttributeId;
use xrf_game_effects::{AttributeChange, EffectApplication, Effects, EffectsContext};
use xrf_game_inventory::{InventoryMut, InventoryRefusal, ItemUse};
use xrf_game_objects::ObjectId;
use xrf_game_sound::{SoundCue, SoundCueKind};
use xrf_game_world::GameWorld;

use crate::phase::resolve_phase::ResolvePhase;
use crate::state::game_medicine::GameMedicine;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Makes every use creatures' intents hold, in id order and each creature's in the order given, as
  /// `CInventory::Eat` makes one: checked again, as the item may have gone since it was asked, then put to the
  /// `inventory.use` guard, then the item takes a use and its section's effects go on its user. What the effects do
  /// at once to health and stamina goes to those systems as a medicine, and the use and its sound are told.
  pub(crate) fn step_uses(&mut self, phase: &ResolvePhase, tick: u64) {
    let users: Vec<ObjectId> = self
      .world
      .stores
      .intents
      .iter()
      .filter(|(_, intent)| !intent.uses.is_empty())
      .map(|(id, _)| id)
      .collect();

    for user in users {
      let items: Vec<ObjectId> = self
        .world
        .stores
        .intents
        .get_mut(user, tick)
        .map(|mut intent| std::mem::take(&mut intent.uses))
        .unwrap_or_default();

      for item in items {
        if let Err(refusal) = self.make_use(phase, (user, item), tick) {
          log::debug!("{user} does not use {item}: {refusal}");
        }
      }
    }
  }

  /// Makes `user`'s use of `item` at `tick`.
  ///
  /// # Errors
  ///
  /// Returns why the inventory refuses it, `CannotUse` where the guard does.
  fn make_use(
    &mut self,
    phase: &ResolvePhase,
    (user, item): (ObjectId, ObjectId),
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

    held.get().check_use(objects, (user, item))?;

    if !(hooks.inventory.before_use.get())(objects, user, item) {
      return Err(InventoryRefusal::CannotUse);
    }

    let used: ItemUse = held.use_item(objects, (user, item))?;
    let changes: Vec<AttributeChange> = Effects::apply(
      EffectApplication {
        target: user,
        effects: static_data.effects.get_item(&used.section),
        source: &used.section,
      },
      EffectsContext {
        definitions: &static_data.effects,
        registry: &static_data.attributes,
        active: effects,
        attributes,
        events: channels.effect_events.write(phase),
        tick,
      },
    );
    let medicine: GameMedicine = Self::find_medicine(user, &changes);

    if !medicine.is_empty() {
      channels.medicines.write(phase).push(medicine);
    }

    if let Some(sound) = &used.sound {
      channels.use_cues.write(phase).push(SoundCue {
        kind: SoundCueKind::Use,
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

  /// Returns what `changes`, the instant changes an item's effects made to attributes other systems keep, do to
  /// `creature`'s health and stamina; one of a rate or another kept attribute has no keeper to make it and is left.
  fn find_medicine(creature: ObjectId, changes: &[AttributeChange]) -> GameMedicine {
    let mut medicine: GameMedicine = GameMedicine::new(creature);

    for change in changes {
      match change.attribute {
        AttributeId::HEALTH => medicine.health += change.amount,
        AttributeId::POWER => medicine.power += change.amount,
        AttributeId::WOUNDS => medicine.wounds += change.amount,
        _ => {}
      }
    }

    medicine
  }
}
