use xrf_game_inventory::{HolderSearch, InventoryCommand};

use crate::phase::act_phase::ActPhase;
use crate::state::game_look_target::GameLookTarget;
use crate::state::game_searchable_holder::GameSearchableHolder;
use crate::state::game_state::GameState;

impl GameState {
  /// Acts on what each creature that asked a use since the last step looks at, in the order asked, as X-Ray's
  /// actor's use key does (`CActor::ActorUse`), from its own mover's eye and the holders it may search: an item it
  /// takes as the inventory's `Take` does, a refusal logged; a holder told searched; nothing looked at, nothing. The
  /// asks are taken, so none waits past the step; a creature without a mover looks at nothing. Only a creature that
  /// asked is looked for, so a tick casts no ray for nobody.
  pub(crate) fn step_interact(&mut self, phase: &ActPhase, tick: u64) {
    for user in std::mem::take(&mut self.use_asks) {
      let holders: Vec<GameSearchableHolder> = self.find_searchable_holders(user);

      match self.find_looked_at(user, &holders) {
        Some(GameLookTarget::Item(item)) => {
          if let Err(refusal) = self.apply_inventory(user, InventoryCommand::Take { item: item.get_raw() }) {
            log::info!("{user} did not take {item} at tick {tick}: {refusal}");
          }
        }
        Some(GameLookTarget::Holder(holder)) => {
          self
            .channels
            .searches
            .write(phase)
            .push(HolderSearch { owner: user, holder });
        }
        None => {}
      }
    }
  }
}
