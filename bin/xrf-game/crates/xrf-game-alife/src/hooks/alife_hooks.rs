use std::sync::Arc;

use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_objects::{ObjectId, ObjectRegistry, ObjectSwitching};

use crate::events::alife_event::AlifeEvent;

/// Switch guard: whether object `id` may go online, or offline.
pub type AlifeSwitchGuard = dyn Fn(&ObjectRegistry, ObjectId) -> bool + Send + Sync;

/// A-Life event listener, reading the registry as the step left it.
pub type AlifeListener = dyn Fn(&ObjectRegistry, &AlifeEvent) + Send + Sync;

/// A-Life's hooks, each holding the engine's behaviour until a script replaces it, read by the switch every sweep.
#[derive(Clone, Debug)]
pub struct AlifeHooks {
  /// Whether an object may go online (`CSE_ALifeObject::can_switch_online`); defaults to its switching flags.
  pub can_switch_online: Hook<AlifeSwitchGuard>,
  /// Whether an object may go offline (`can_switch_offline`); defaults to its switching flags, excluding dead creatures
  /// and empty ammo boxes (`ObjectRegistry::may_go_offline`).
  pub can_switch_offline: Hook<AlifeSwitchGuard>,
  /// An object went online or offline; the default does nothing.
  pub on_switched: Hook<AlifeListener>,
}

impl Default for AlifeHooks {
  fn default() -> Self {
    Self {
      can_switch_online: Hook::new(
        "alife.can_switch_online",
        HookKind::Guard,
        Arc::new(Self::can_switch_online),
      ),
      can_switch_offline: Hook::new(
        "alife.can_switch_offline",
        HookKind::Guard,
        Arc::new(Self::can_switch_offline),
      ),
      on_switched: Hook::new(
        "alife.on_switched",
        HookKind::Event,
        Arc::new(|_: &ObjectRegistry, _: &AlifeEvent| {}),
      ),
    }
  }
}

impl AlifeHooks {
  /// Lists every hook with its kind and whether it holds its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self {
      can_switch_online,
      can_switch_offline,
      on_switched,
    } = self;

    vec![
      can_switch_online.get_listing(),
      can_switch_offline.get_listing(),
      on_switched.get_listing(),
    ]
  }

  fn can_switch_online(objects: &ObjectRegistry, id: ObjectId) -> bool {
    objects.get_records().get(id).is_some_and(|record| {
      matches!(
        record.switching,
        ObjectSwitching::ByDistance | ObjectSwitching::AlwaysOnline | ObjectSwitching::Group
      )
    })
  }

  fn can_switch_offline(objects: &ObjectRegistry, id: ObjectId) -> bool {
    objects.may_go_offline(id)
      && objects.get_records().get(id).is_some_and(|record| {
        matches!(
          record.switching,
          ObjectSwitching::ByDistance | ObjectSwitching::AlwaysOffline | ObjectSwitching::Group
        )
      })
  }
}
