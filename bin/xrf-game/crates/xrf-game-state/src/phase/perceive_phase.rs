use xrf_game_behaviour::{Perception, PerceptionContext};
use xrf_game_contract::{Hit, SoundCue};
use xrf_game_health::CreatureDeath;
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_game_world::{Persistent, Store};

use crate::state::game_state::GameState;

impl GameState {
  /// Updates creatures' memories with who struck them and whom they heard this tick, and clears those of the dead.
  ///
  /// The dead include creatures a script set to zero health, whose death is reported next tick. A tick without hits,
  /// sounds or deaths touches nothing.
  pub(crate) fn step_perceive(&mut self, time: &LoopTime) {
    let hits: &[Hit] = self.channels.hits.get();
    // In phase order; without sounds this allocates nothing.
    let cues: Vec<&SoundCue> = self
      .channels
      .cues
      .get()
      .iter()
      .chain(self.channels.explosion_cues.get())
      .chain(self.channels.use_cues.get())
      .chain(self.channels.contact_cues.get())
      .collect();
    let deaths: &[CreatureDeath] = self.channels.deaths.get();
    let killed: &Store<u64, Persistent> = &self.world.stores.health.killed;

    if hits.is_empty() && cues.is_empty() && deaths.is_empty() && killed.is_empty() {
      return;
    }

    let dead: Vec<ObjectId> = deaths
      .iter()
      .map(|death| death.creature)
      .chain(killed.iter().map(|(id, _)| id))
      .collect();

    Perception::step(
      time,
      PerceptionContext {
        definitions: &self.static_data.perception,
        objects: &self.world.objects,
        player: self.world.player,
        hits,
        cues: &cues,
        sound_ranges: self.caches.sound_ranges_mut(),
        dead: &dead,
        memories: &mut self.world.stores.memories,
      },
    );
  }
}
