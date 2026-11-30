use xrf_game_movement::{MovementInputKind, MovementInputState};

use crate::layer::game_player_sent::GamePlayerSent;
use crate::layer::game_player_taken::GamePlayerTaken;

/// What the actor holds as play can know it, which every release the player's layer decides on reads: what the loop
/// took by its latest frame, with the inputs sent since that it may not have taken yet played over it. So a refused
/// input changes nothing, keys the loop holds from a replay count, and a release sent and not yet taken, as while
/// paused, is not sent again.
///
/// An input sent is taken by the tick after the latest frame read once it was sent, or the one after that where the
/// loop had gathered that tick's commands already; one held still takes it at the first tick it steps again. So it is
/// kept until a frame [`Self::TAKEN_WITHIN`] ticks past it. Played again over a frame that took it already, it changes
/// nothing, as each input sets or clears its own keys.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerHeld {
  /// The inputs sent that the latest frame may not hold yet, in the order sent.
  sent: Vec<GamePlayerSent>,
}

impl GamePlayerHeld {
  /// Ticks past the latest frame read once an input was sent by which the loop took it.
  const TAKEN_WITHIN: u64 = 2;

  /// Notes `kind`, sent and taken into the loop's channel once its latest frame stood at `tick`.
  pub(crate) fn note(&mut self, kind: MovementInputKind, tick: u64) {
    self.sent.push(GamePlayerSent { tick, kind });
  }

  /// Whether the actor holds any key: by `taken`, the latest frame, none before the first, with what was sent since
  /// it played over it; the inputs `taken` holds for certain are let go.
  pub(crate) fn is_any_held(&mut self, taken: Option<GamePlayerTaken>) -> bool {
    let GamePlayerTaken { tick, held } = taken.unwrap_or_default();
    let mut held: MovementInputState = held;

    self.sent.retain(|sent| sent.tick + Self::TAKEN_WITHIN > tick);

    for sent in &self.sent {
      held.apply(sent.kind);
    }

    held.is_any_held()
  }
}
