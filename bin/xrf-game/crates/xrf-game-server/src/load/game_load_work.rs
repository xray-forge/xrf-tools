use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::opening::game_opening::GameOpening;
use crate::load::restore::game_restore::GameRestore;
use crate::load::travel::game_travel::GameTravel;

/// Work of a load while it runs.
pub(crate) enum GameLoadWork<P: GameLoadParts> {
  /// Game opening on its own thread.
  Opening(GameOpening<P>),
  /// Level change of the running game.
  Travel(Box<GameTravel<P>>),
  /// Save the running game's loop restores.
  Restore(GameRestore),
}

impl<P: GameLoadParts> GameLoadWork<P> {
  /// Returns the kind of load the work belongs to.
  pub(crate) fn get_kind(&self) -> GameLoadKind {
    match self {
      Self::Opening(_) => GameLoadKind::Opening,
      Self::Travel(travel) => travel.get_kind(),
      Self::Restore(_) => GameLoadKind::Restore,
    }
  }
}
