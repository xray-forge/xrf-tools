use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::opening::game_opening::GameOpening;
use crate::load::restore::game_restore::GameRestore;
use crate::load::travel::game_travel::GameTravel;

/// The server's work of a load while it runs.
pub(crate) enum GameLoadWork<P: GameLoadParts> {
  /// A game opening on its own thread.
  Opening(GameOpening<P>),
  /// The running game's level change.
  Travel(Box<GameTravel<P>>),
  /// A save the running game's loop puts in place.
  Restore(GameRestore),
}

impl<P: GameLoadParts> GameLoadWork<P> {
  /// Returns the kind of the load the work is of.
  pub(crate) fn get_kind(&self) -> GameLoadKind {
    match self {
      Self::Opening(_) => GameLoadKind::Opening,
      Self::Travel(travel) => travel.get_kind(),
      Self::Restore(_) => GameLoadKind::Restore,
    }
  }
}
