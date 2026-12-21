use std::sync::Arc;

use xrf_game_contract::Hit;
use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_spawn::AlifeClass;

use crate::script::game_object_api::GameObjectApi;

/// A before-hit guard (`_G.<class>__BeforeHitCallback`): given the hit its target is about to take, it may rewrite the
/// hit in place, and refuses it by returning false, as the engine returns before `ApplyScriptHit`.
pub(crate) type BeforeHitGuard = dyn Fn(&mut GameObjectApi<'_>, &mut Hit) -> bool + Send + Sync;

/// The before-hit guards by the class of the creature hit, each under the global name the engine calls: the actor's
/// (`Actor.cpp:686`), a stalker's (`ai_stalker_fire.cpp:413`) and a monster's (`base_monster.cpp:474`). Each holds a
/// guard letting every hit through until a script replaces it.
#[derive(Clone, Debug)]
pub(crate) struct BeforeHitGuards {
  pub(crate) actor: Hook<BeforeHitGuard>,
  stalker: Hook<BeforeHitGuard>,
  monster: Hook<BeforeHitGuard>,
}

impl Default for BeforeHitGuards {
  fn default() -> Self {
    let allow = || Arc::new(|_: &mut GameObjectApi<'_>, _: &mut Hit| true) as Arc<BeforeHitGuard>;

    Self {
      actor: Hook::new("CActor__BeforeHitCallback", HookKind::Guard, allow()),
      stalker: Hook::new("CAI_Stalker__BeforeHitCallback", HookKind::Guard, allow()),
      monster: Hook::new("CBaseMonster__BeforeHitCallback", HookKind::Guard, allow()),
    }
  }
}

impl BeforeHitGuards {
  /// Returns the guard for a creature of `class`; `None` for a class no guard covers.
  pub(crate) fn find(&self, class: AlifeClass) -> Option<&Hook<BeforeHitGuard>> {
    match class {
      AlifeClass::SeActor | AlifeClass::ClearSkySeActor => Some(&self.actor),
      AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker => Some(&self.stalker),
      AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster => Some(&self.monster),
      _ => None,
    }
  }

  /// Returns the guard the engine calls by global `name`; `None` for a name no guard has.
  pub(crate) fn find_by_name(&mut self, name: &str) -> Option<&mut Hook<BeforeHitGuard>> {
    [&mut self.actor, &mut self.stalker, &mut self.monster]
      .into_iter()
      .find(|hook| hook.get_name() == name)
  }

  /// Returns whether every guard still lets every hit through, so the seam need not open the world to scripts.
  pub(crate) fn is_default(&self) -> bool {
    self.actor.is_default() && self.stalker.is_default() && self.monster.is_default()
  }

  pub(crate) fn list(&self) -> Vec<HookListing> {
    vec![
      self.actor.get_listing(),
      self.stalker.get_listing(),
      self.monster.get_listing(),
    ]
  }
}
