use xrf_error::XrfResult;
use xrf_game_effects::Effects;
use xrf_game_facts::FactId;
use xrf_game_serialization::{
  StateEncoder, StateKeyChanges, StateKeys, StateReadMode, StateReadNote, StateReader, StateResources, StateSerialize,
};
use xrf_game_world::GameWorld;

use crate::state::game_progress::GameProgress;
use crate::state::game_rules::GameRules;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::level::game_saved_level::GameSavedLevel;

/// Saved parts of the game state, copied from the running game between ticks. A save encodes them off the loop's
/// thread, and a load puts them in place.
///
/// They write the same as [`GameState::write_saved`], which a test
/// pins, so [`GameStateDigest::of_saved`](crate::state::digest::game_state_digest::GameStateDigest::of_saved) equals
/// the game's digest.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct GameSaved {
  #[state(required)]
  pub world: GameWorld<GameStores>,
  #[state(required)]
  pub progress: GameProgress,
  /// Optional: a save made before rules existed gets the default ones, with a read note.
  pub rules: GameRules,
  #[state(required)]
  pub level: GameSavedLevel,
}

impl GameSaved {
  /// Encodes the parts as a save's body, naming game data by `keys`.
  ///
  /// # Errors
  ///
  /// Returns an error when the encoding does not finish.
  pub fn encode(&self, keys: &StateKeys<'_>) -> XrfResult<Vec<u8>> {
    let mut encoder: StateEncoder<'_> = StateEncoder::new(keys);

    self.write(&mut encoder);

    encoder.finish()
  }

  /// Fits a save that was read to `game`, whose definitions and scripts may have changed since as `changes`
  /// tells, and returns a line for each part that no longer fits and is dropped, moved or added. Changed rules and
  /// state machines are evaluated on the next tick, the modifiers of effects are summed again, held items whose slot is
  /// gone or full find another place, objects on a changed level take its nearest graph vertices, subscriptions to
  /// handlers that are gone end, and a difficulty that the save lacks starts at its default preset.
  ///
  /// Prove the save by its digest before this, and put it in place ([`GameState::load_saved`]) after.
  pub fn reconcile(&mut self, game: &GameState, changes: &StateKeyChanges) -> Vec<String> {
    let static_data: &GameStaticData = &game.static_data;
    let GameProgress {
      facts,
      world_rules,
      state_machines,
      time,
      // Of objects, which name no definition by a key.
      transfers: _,
      life_changes: _,
      // Read by the names of the events, so one no longer declared is already left out.
      emitted_events: _,
    } = &mut self.progress;
    // The tick stepped last, as the next step writes rows after this and model keys must see them change again.
    let tick: u64 = time.get_tick().saturating_sub(1);
    let changed_facts: Vec<FactId> = static_data.facts.list_changed(changes);
    let mut dropped: Vec<String> = facts.reconcile(&static_data.facts);

    world_rules.reconcile(&static_data.world_rules, &changed_facts, changes);
    dropped.extend(state_machines.reconcile(&static_data.state_machines, &changed_facts, changes));

    let added: Vec<&str> = static_data.difficulties.complete(&mut self.rules.difficulties);

    dropped.extend(
      added
        .into_iter()
        .map(|difficulty| format!("the save lacks the difficulty '{difficulty}', which starts at its default preset")),
    );

    Effects::reconcile(
      &static_data.effects,
      &self.world.stores.effects,
      &mut self.world.stores.attributes,
      tick,
    );

    dropped.extend(
      static_data
        .get_inventory_mut(&mut self.world.stores.inventory, tick)
        .reconcile(&self.world.objects),
    );

    dropped.extend(self.world.stores.scripts.reconcile(&game.hooks.scripts, tick));

    let moved: usize = self.world.objects.reconcile(&static_data.graph, changes);

    if moved > 0 {
      dropped.push(format!(
        "{moved} objects stand at another graph vertex, as the graph of their levels changed"
      ));
    }

    dropped
  }

  /// Reads a save's body tolerantly, finding game data by `keys` and creatures' body models through `resources`.
  ///
  /// The notes list what was skipped: fields added or removed since, and entries that name missing data.
  ///
  /// # Errors
  ///
  /// Returns an error when the body is damaged or lacks a required part.
  pub(crate) fn decode(
    body: &[u8],
    keys: &StateKeys<'_>,
    resources: &mut dyn StateResources,
  ) -> XrfResult<(Self, Vec<StateReadNote>)> {
    let mut reader: StateReader<'_> = StateReader::new(body, StateReadMode::Tolerant, keys)?.with_resources(resources);
    let saved: Self = reader.read_whole()?;

    Ok((saved, reader.get_notes().to_vec()))
  }
}
