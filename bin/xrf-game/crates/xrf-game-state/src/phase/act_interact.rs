use xrf_collections::OrderedMap;
use xrf_game_inventory::{HolderSearch, InventoryCommand};
use xrf_game_objects::ObjectId;

use crate::phase::act_phase::ActPhase;
use crate::state::game_look_target::GameLookTarget;
use crate::state::game_searchable_holder::GameSearchableHolder;
use crate::state::game_state::GameState;

impl GameState {
  /// Acts on what each creature that pressed its use key looks at, once per press, in id order (`CActor::ActorUse`).
  ///
  /// An item is taken as the inventory's `Take` does, with a refusal logged, and a holder is reported as searched. The
  /// look starts at the creature's own eye, so one without a body finds nothing. A knocked-down creature's presses are
  /// dropped, and without presses no ray is cast.
  pub(crate) fn step_interact(&mut self, phase: &ActPhase, tick: u64) {
    let presses: OrderedMap<ObjectId, u8> = self.world.stores.take_requests(tick, |row| {
      (row.use_presses > 0).then(|| std::mem::take(&mut row.use_presses))
    });

    for user in presses
      .into_iter()
      .flat_map(|(user, count)| (0..count).map(move |_| user))
    {
      if self.world.stores.knockdowns.contains(user) {
        continue;
      }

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
