use xrf_game_effects::{Effects, EffectsContext};
use xrf_game_loop::LoopTime;
use xrf_game_world::GameWorld;

use crate::phase::resolve_phase::ResolvePhase;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Takes off the effects that end at the tick of `time`, then answers the requests to put effects on and to take them
  /// off.
  pub(crate) fn step_effects(&mut self, phase: &ResolvePhase, time: &LoopTime) {
    let Self {
      world: GameWorld { objects, stores, .. },
      progress,
      static_data,
      channels,
      ..
    } = self;
    let GameStores {
      effects,
      effect_requests,
      attributes,
      ..
    } = stores;
    let mut context: EffectsContext<'_> = EffectsContext {
      definitions: &static_data.effects,
      registry: &static_data.attributes,
      active: effects,
      attributes,
      events: channels.effect_events.write(phase),
      time: progress.time.get_effect_time(time),
    };

    Effects::step(context.reborrow());
    Effects::answer(
      effect_requests,
      objects,
      channels.attribute_changes.write(phase),
      context,
    );
  }
}
