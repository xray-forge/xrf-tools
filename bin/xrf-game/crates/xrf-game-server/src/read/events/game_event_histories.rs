use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::events::game_damage_history::GameDamageHistory;
use crate::read::events::game_effect_history::GameEffectHistory;

/// Histories of a game's events since it began or was loaded, for the developer tools.
#[derive(Debug, Default)]
pub struct GameEventHistories {
  pub alife: GameAlifeHistory,
  pub damage: GameDamageHistory,
  pub effects: GameEffectHistory,
}

impl GameEventHistories {
  /// Starts every history anew when `restores`, the loop's count of loads, changed since the last call.
  pub(crate) fn follow_restores(&mut self, restores: u64) {
    self.alife.follow_restores(restores);
    self.damage.follow_restores(restores);
    self.effects.follow_restores(restores);
  }
}
