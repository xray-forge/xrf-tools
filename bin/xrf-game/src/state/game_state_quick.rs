use xrf_game_inventory::{Inventory, QuickSlots};
use xrf_game_objects::ObjectId;

use crate::state::game_quick_frame::GameQuickFrame;
use crate::state::game_state::GameState;

impl GameState {
  /// `owner`'s quick slots that name a section, in slot order, each with how many of it the owner holds.
  pub(crate) fn get_quick_frames(&self, owner: ObjectId) -> Vec<GameQuickFrame> {
    let inventory: Inventory<'_> = self.get_inventory();

    (1..=QuickSlots::COUNT as u8)
      .filter_map(|slot| {
        let section: &str = inventory.get_quick_section(owner, slot).ok()?;

        Some(GameQuickFrame {
          slot,
          section: String::from(section),
          count: inventory.count_section(&self.world.objects, owner, section),
        })
      })
      .collect()
  }
}
