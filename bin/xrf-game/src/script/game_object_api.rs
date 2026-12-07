use std::sync::Arc;

use xrf_game_inventory::ItemConfigs;
use xrf_game_objects::{ObjectAmmo, ObjectId, ObjectItem, ObjectWeapon};
use xrf_game_script::CallbackKind;
use xrf_game_world::GameWorld;
use xrf_random::{RandomAddress, RandomStream};
use xrf_spawn::AlifeClass;

use crate::script::resolved_hooks::ResolvedHooks;
use crate::script::script_callbacks::{ScriptCallback, ScriptCallbacks};
use crate::script::script_event::ScriptEvent;
use crate::state::game_stores::GameStores;

/// The world as a script sees it at a yield point (`game_object` and `alife()`), over `&mut` world access: a setter
/// writes its store at once, so the script reads its own writes in the same call. Created objects get their id and
/// record at once; their other rows join when the yield ends (`close`), as monolith's spawn queue spawns them after
/// the script returns (`Level_network_spawn.cpp`). Scripts draw from the script stream of the object they run for.
/// Methods are grouped by domain beside this file.
pub struct GameObjectApi<'w> {
  pub(crate) world: &'w mut GameWorld<GameStores>,
  pub(crate) items: &'w ItemConfigs,
  pub(crate) hooks: &'w ResolvedHooks,
  pub(crate) callbacks: &'w mut ScriptCallbacks,
  pub(crate) tick: u64,
  /// The object the script runs for, whose stream it draws from.
  subject: ObjectId,
  random: Option<RandomStream>,
  /// Objects created during the yield, their rows waiting for its end.
  pub(crate) created: Vec<ObjectId>,
}

impl<'w> GameObjectApi<'w> {
  /// Random domain of every script draw.
  pub const RANDOM_DOMAIN: u64 = RandomAddress::domain("scripts");

  /// Opens `world` to scripts at `tick`, with the item sections created objects are made by, and the `hooks` and
  /// `callbacks` scripts bind binders and set callbacks with.
  pub fn new(
    (world, items): (&'w mut GameWorld<GameStores>, &'w ItemConfigs),
    (hooks, callbacks): (&'w ResolvedHooks, &'w mut ScriptCallbacks),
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

  /// Runs the next script for `subject`, which draws from its own stream.
  pub fn enter(&mut self, subject: ObjectId) {
    self.subject = subject;
    self.random = None;
  }

  pub fn get_subject(&self) -> ObjectId {
    self.subject
  }

  pub fn get_tick(&self) -> u64 {
    self.tick
  }

  /// Returns the next draw in [0, 1) of the subject's script stream (`math.random()`), keyed by the subject, the tick
  /// and the subject's count of scripts run in it, so one object's scripts never shift another's draws.
  pub fn draw(&mut self) -> f64 {
    let GameWorld { random, .. } = &mut *self.world;
    let (subject, tick): (ObjectId, u64) = (self.subject, self.tick);

    self
      .random
      .get_or_insert_with(|| random.next(Self::RANDOM_DOMAIN, subject, tick))
      .next_f64()
  }

  /// Fires `event` on `object`: its own callback of the event's kind, then every global one in registration order.
  pub fn fire(&mut self, object: ObjectId, event: &ScriptEvent) {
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

  /// Ends the yield: every object created in it gets the rows of its kind, new and full, and comes online, as a spawn
  /// queued during a script is spawned once the script returns.
  pub fn close(self) {
    let Self {
      world,
      items,
      created,
      tick,
      ..
    } = self;

    for id in created {
      let Some((section, class)): Option<(String, AlifeClass)> = world
        .objects
        .get_records()
        .get(id)
        .map(|record| (record.section.clone(), AlifeClass::from_cls_id(&record.class)))
      else {
        continue;
      };

      world.objects.set_item(
        id,
        ObjectItem {
          condition: ObjectItem::NEW_CONDITION,
        },
      );

      if let Some(rounds) = items.get(&section).and_then(|config| config.box_size) {
        world.objects.set_ammo(id, ObjectAmmo { rounds });
      }

      if class.is_weapon() {
        world.objects.set_weapon(
          id,
          ObjectWeapon {
            rounds: 0,
            ammo_type: 0,
            addon_flags: 0,
          },
        );
      }

      world.objects.bring_online(id, tick);
    }
  }
}
