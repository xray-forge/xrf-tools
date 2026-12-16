//! Control commands reach the creature they name: refused, changing nothing, for an id naming no object or a creature
//! no controller drives, and a heading told one creature turns it alone.

use std::time::Duration;

use xrf_game_contract::{CreatureIntent, MovementHeading, MovementInputKind, WeaponCommand};
use xrf_game_loop::{LoopOutcome, LoopState};
use xrf_game_movement::MovementInput;
use xrf_game_objects::ObjectId;

use crate::fixtures::fixture_states::{player_id, state};
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_control_command::GameControlCommand;
use crate::state::game_control_error::GameControlError;
use crate::state::game_error::GameError;
use crate::state::game_state::GameState;

/// A stalker of the fixtures' field, which no controller drives until a test gives it an intent.
const STALKER: u32 = 3;

/// Returns the command telling `creature` `control`.
fn control(creature: u64, control: GameControl) -> GameCommand {
  GameCommand::Control(GameControlCommand { creature, control })
}

/// Returns the digest of `game` at its tick.
fn digest(game: &GameState) -> GameStateDigest {
  GameStateDigest::of(game.progress.time.get_tick(), game)
}

#[test]
fn refuses_a_control_for_no_object_or_a_creature_without_an_intent_changing_nothing() {
  let mut game: GameState = state();
  let stalker: ObjectId = ObjectId::of_index(STALKER);
  let before: GameStateDigest = digest(&game);
  let face: GameControl = GameControl::Face(MovementHeading { yaw: 1.0, pitch: 0.0 });

  assert!(
    game.world.stores.intents.get(stalker).is_none(),
    "no controller drives it"
  );

  for refused in [
    GameControl::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::ReleaseAll,
    }),
    face.clone(),
    GameControl::Weapon(WeaponCommand::Reload),
    GameControl::Use,
  ] {
    assert_eq!(
      game.apply(control(stalker.get_raw(), refused)),
      LoopOutcome::Refused(GameError::Control(GameControlError::NoIntent {
        creature: stalker.get_raw()
      }))
    );
  }

  let nobody: u64 = ObjectId::of_index(9_999).get_raw();

  assert_eq!(
    game.apply(control(nobody, face)),
    LoopOutcome::Refused(GameError::Control(GameControlError::NoObject { creature: nobody }))
  );
  assert_eq!(digest(&game), before);
}

#[test]
fn a_face_for_a_creature_with_an_intent_turns_it_alone() {
  let mut game: GameState = state();
  let stalker: ObjectId = ObjectId::of_index(STALKER);
  let heading: MovementHeading = MovementHeading { yaw: 1.25, pitch: -0.5 };
  let player: MovementHeading = game.get_player_heading();

  game.world.stores.intents.insert(stalker, CreatureIntent::default(), 0);

  assert_eq!(
    game.apply(control(stalker.get_raw(), GameControl::Face(heading))),
    LoopOutcome::Taken
  );
  assert_eq!(
    game.world.stores.intents.get(stalker).map(|intent| intent.heading),
    Some(heading)
  );
  assert_eq!(game.get_player_heading(), player, "the player faces where it did");
  assert_ne!(player, heading);
  assert!(game.world.stores.intents.get(player_id()).is_some());
}
