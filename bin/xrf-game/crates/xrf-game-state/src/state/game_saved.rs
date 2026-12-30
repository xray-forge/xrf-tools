use xrf_error::XrfResult;
use xrf_game_effects::Effects;
use xrf_game_facts::FactId;
use xrf_game_inventory::InventoryMut;
use xrf_game_serialization::{
  StateEncoder, StateKeyChanges, StateKeys, StateReadMode, StateReadNote, StateReader, StateResources, StateSerialize,
};
use xrf_game_world::GameWorld;

use crate::state::game_progress::GameProgress;
use crate::state::game_rules::GameRules;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::level::game_saved_level::GameSavedLevel;

/// Saved parts of the game state, copied from the running game between ticks. A save encodes them off the loop's
/// thread, and a load puts them in place.
///
/// They write the same as [`GameState::write_saved`](crate::state::game_state::GameState::write_saved), which a test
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
  /// Names and versions of the saved parts. A version changes only when a migration must read the part's older meaning.
  pub const PARTS: [(&'static str, u32); 4] = [("world", 1), ("progress", 1), ("rules", 1), ("level", 1)];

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

  /// Fits a save that was read to the game of `static_data`, whose definitions may have changed since as `changes`
  /// tells, and returns a line for each part that no longer fits and is dropped, moved or added. Changed rules and
  /// state machines are evaluated on the next tick, the modifiers of effects are summed again, held items whose slot is
  /// gone are placed again, objects on a changed level take its nearest graph vertices, and a difficulty that the save
  /// lacks starts at its default preset.
  ///
  /// Prove the save by its digest before this, and put it in place ([`GameState::load_saved`]) after.
  ///
  /// [`GameState::load_saved`]: crate::state::game_state::GameState::load_saved
  pub fn reconcile(&mut self, static_data: &GameStaticData, changes: &StateKeyChanges) -> Vec<String> {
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
    let tick: u64 = time.get_tick();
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

    let placed: usize = InventoryMut {
      config: &static_data.inventory,
      items: &static_data.items,
      stores: &mut self.world.stores.inventory,
      tick,
    }
    .place_lost(&self.world.objects);

    if placed > 0 {
      dropped.push(format!(
        "{placed} held items are placed again, as nothing declares the slots they were in"
      ));
    }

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
