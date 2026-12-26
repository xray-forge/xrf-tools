use std::sync::Arc;

use xrf_game_inventory::ItemDefinitions;
use xrf_game_objects::ObjectId;
use xrf_game_script::CallbackKind;
use xrf_game_world::GameWorld;
use xrf_random::{RandomAddress, RandomStream};

use crate::script::resolved_hooks::ResolvedHooks;
use crate::script::script_callbacks::{ScriptCallback, ScriptCallbacks};
use crate::script::script_event::ScriptEvent;
use crate::state::game_stores::GameStores;

/// World access of a running script (`game_object` and `alife()`). A setter writes at once, so the script reads its own
/// writes.
///
/// A created object gets its id and record at once and its other rows when the yield ends (`close`), as the engine
/// spawns after the script returns (`Level_network_spawn.cpp`). Random draws use the stream of the object the script
/// runs for.
pub struct GameObjectApi<'w> {
  pub(crate) world: &'w mut GameWorld<GameStores>,
  pub(crate) items: &'w ItemDefinitions,
  pub(crate) hooks: &'w ResolvedHooks,
  pub(crate) callbacks: &'w mut ScriptCallbacks,
  pub(crate) tick: u64,
  /// Object the script runs for.
  subject: ObjectId,
  random: Option<RandomStream>,
  /// Objects created during the yield, completed at its end.
  pub(crate) created: Vec<ObjectId>,
}

impl<'w> GameObjectApi<'w> {
  /// Random domain of script draws.
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("scripts");

  /// Opens `world` to scripts at `tick`.
  ///
  /// `items` defines the objects scripts can create; scripts bind binders through `hooks` and set callbacks through
  /// `callbacks`.
  pub(crate) fn new(
    world: &'w mut GameWorld<GameStores>,
    items: &'w ItemDefinitions,
    hooks: &'w ResolvedHooks,
    callbacks: &'w mut ScriptCallbacks,
    tick: u64,
  ) -> Self {
    let subject: ObjectId = world.player;

    Self {
      world,
      items,
      hooks,
      callbacks,
      tick,
      subject,
      random: None,
      created: Vec::new(),
    }
  }

  /// Makes `subject` the object the next script runs for, with its own random stream.
  pub(crate) fn enter(&mut self, subject: ObjectId) {
    self.subject = subject;
    self.random = None;
  }

  pub(crate) fn get_subject(&self) -> ObjectId {
    self.subject
  }

  pub fn get_tick(&self) -> u64 {
    self.tick
  }

  /// Returns the next draw in [0, 1) of the subject's script stream (`math.random()`).
  ///
  /// The stream is keyed by the subject, the tick and the subject's count of scripts run in it, so one object's scripts
  /// never shift another's draws.
  pub fn draw(&mut self) -> f64 {
    let GameWorld { random, .. } = &mut *self.world;
    let (subject, tick): (ObjectId, u64) = (self.subject, self.tick);

    self
      .random
      .get_or_insert_with(|| random.next(Self::RANDOM_DOMAIN, subject, tick))
      .next_f64()
  }

  /// Fires `event` on `object`: first its own callback of the kind, then every global one in registration order.
  pub(crate) fn fire(&mut self, object: ObjectId, event: &ScriptEvent) {
    let kind: CallbackKind = event.get_kind();
    let own: Option<Arc<ScriptCallback>> = self.callbacks.get(object, kind);
    let hooks: &ResolvedHooks = self.hooks;

    self.enter(object);

    if let Some(callback) = own {
      callback(self, object, event);
    }

    for callback in hooks.callbacks.get(&kind).into_iter().flatten() {
      callback(self, object, event);
    }
  }

  /// Ends the yield: every item created in it is filled by [`ItemDefinitions::fill_made`] and comes online.
  pub(crate) fn close(self) {
    let Self {
      world,
      items,
      created,
      tick,
      ..
    } = self;

    for id in created {
      if items.fill_made(&mut world.objects, id) {
        world.objects.bring_online(id, tick);
      }
    }
  }
}
