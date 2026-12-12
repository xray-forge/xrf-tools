use crate::state::game_item_frame::GameItemFrame;
use crate::state::game_quick_frame::GameQuickFrame;

/// An owner's inventory for presentation: what it holds in place order (slots by number, then the belt and the ruck),
/// the slot in hand, the quick slots naming a section, and the weight carried against what it may carry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameInventoryFrame {
  pub items: Vec<GameItemFrame>,
  pub active_slot: u8,
  pub quick: Vec<GameQuickFrame>,
  pub weight_kg: f32,
  pub max_weight_kg: f32,
}
