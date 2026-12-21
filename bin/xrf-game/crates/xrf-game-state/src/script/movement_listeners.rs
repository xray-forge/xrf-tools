use std::sync::Arc;

use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_movement::MovementEvent;

use crate::script::game_object_api::GameObjectApi;

/// A movement listener: told the jump or landing of the actor the API has entered, reading and writing the world as
/// its movement left it.
pub(crate) type MovementListener = dyn Fn(&mut GameObjectApi<'_>, &MovementEvent) + Send + Sync;

/// The listeners the engine calls by global name as the actor moves: on a jump (`CActor_on_jump`,
/// `Actor_Movement.cpp`) and on a landing, told its speed (`CActor_on_land`, `Actor_Movement.cpp`). Each does nothing
/// until a script replaces it.
#[derive(Clone, Debug)]
pub(crate) struct MovementListeners {
  on_jump: Hook<MovementListener>,
  on_land: Hook<MovementListener>,
}

impl Default for MovementListeners {
  fn default() -> Self {
    let ignore = || Arc::new(|_: &mut GameObjectApi<'_>, _: &MovementEvent| {}) as Arc<MovementListener>;

    Self {
      on_jump: Hook::new("CActor_on_jump", HookKind::Event, ignore()),
      on_land: Hook::new("CActor_on_land", HookKind::Event, ignore()),
    }
  }
}

impl MovementListeners {
  /// Returns the listener told `event`; `None` for a step, which no listener hears.
  pub(crate) fn find(&self, event: &MovementEvent) -> Option<&Hook<MovementListener>> {
    match event {
      MovementEvent::Jump(_) => Some(&self.on_jump),
      MovementEvent::Landing(_) => Some(&self.on_land),
      MovementEvent::Step(_) => None,
    }
  }

  /// Returns the listener the engine calls by global `name`; `None` for a name no listener has.
  pub(crate) fn find_by_name(&mut self, name: &str) -> Option<&mut Hook<MovementListener>> {
    [&mut self.on_jump, &mut self.on_land]
      .into_iter()
      .find(|hook| hook.get_name() == name)
  }

  /// Returns whether every listener still does nothing, so the seam need not open the world to scripts.
  pub(crate) fn is_default(&self) -> bool {
    self.on_jump.is_default() && self.on_land.is_default()
  }

  pub(crate) fn list(&self) -> Vec<HookListing> {
    vec![self.on_jump.get_listing(), self.on_land.get_listing()]
  }
}
