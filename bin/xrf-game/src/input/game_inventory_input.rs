use xrf_game_inventory::{InventoryCommand, InventoryMut};
use xrf_math::glam::Vec3;

use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_inventory_ask::GameInventoryAsk;
use crate::input::game_look_candidate::GameLookCandidate;
use crate::input::game_look_target::GameLookTarget;
use crate::screen::game_screen::GameScreen;
use crate::state::game_frame::GameFrame;
use crate::state::game_pose::GamePose;

/// Inventory keys read against the latest frame: use takes the item looked at by the call-of-duty pickup's rule
/// (`CActor::PickupModeUpdate_COD`) or searches the holder looked at in the loot window; drop drops the item in hand;
/// a slot key takes its item in hand or puts it away (`CInventory::Action`'s `kWPN_1` to `kWPN_6`); a quick use key
/// uses what its quick slot names (`kQUICK_USE_1` to `kQUICK_USE_4`); the inventory key opens its window. The loop
/// checks the reach again when it takes or searches.
pub(crate) struct GameInventoryInput;

impl GameInventoryInput {
  /// How far an item or holder may lie off the view ray and still be picked, in metres.
  pub(crate) const RAY_RADIUS: f32 = 1.0;

  /// Returns what `press` asks in `frame`; `None` for other keys, with nothing looked at, or dropping with empty hands.
  pub(crate) fn read(press: GameBindingPress, frame: &GameFrame) -> Option<GameInventoryAsk> {
    let owner: u64 = frame.player.get_raw();
    let command: InventoryCommand = match press {
      GameBindingPress::Use => match Self::find_looked_at(frame)? {
        GameLookTarget::Item(item) => InventoryCommand::Take {
          owner,
          item: item.get_raw(),
        },
        GameLookTarget::Holder(holder) => return Some(GameInventoryAsk::Open(GameScreen::Loot { holder })),
      },
      GameBindingPress::Drop => InventoryCommand::Drop {
        owner,
        item: frame.active_item?.get_raw(),
      },
      GameBindingPress::Slot(slot) => InventoryCommand::Activate { owner, slot },
      GameBindingPress::QuickUse(slot) => InventoryCommand::UseQuick { owner, slot },
      GameBindingPress::Inventory => return Some(GameInventoryAsk::Open(GameScreen::Inventory)),
      GameBindingPress::Movement(_) | GameBindingPress::Weapon(_) | GameBindingPress::Screenshot => return None,
    };

    Some(GameInventoryAsk::Command(command))
  }

  /// Returns what lies ahead of the eye at most `RAY_RADIUS` off the view ray, the one nearest the ray, then the nearer
  /// one: a free-standing takeable item within the loop's pickup reach, or a holder the frame offers to search, which
  /// the loop already found within its loot reach of the player's feet.
  pub(crate) fn find_looked_at(frame: &GameFrame) -> Option<GameLookTarget> {
    let eye: Vec3 = frame.camera.position;
    let forward: Vec3 = frame.camera.get_forward().normalize_or_zero();
    let items = frame
      .poses
      .iter()
      .filter(|pose: &&GamePose| pose.is_takeable && pose.holder.is_none())
      .map(|pose| (GameLookTarget::Item(pose.id), pose.position, InventoryMut::PICKUP_REACH));
    let holders = frame
      .loot
      .iter()
      .map(|loot| (GameLookTarget::Holder(loot.holder), loot.position, f32::INFINITY));

    items
      .chain(holders)
      .filter_map(|(target, position, reach)| {
        let offset: Vec3 = position - eye;
        let along: f32 = offset.dot(forward);
        let distance: f32 = offset.length();
        let off_ray: f32 = (offset - forward * along).length();

        (along >= 0.0 && distance <= reach && off_ray <= Self::RAY_RADIUS).then_some(GameLookCandidate {
          target,
          off_ray,
          distance,
        })
      })
      .min_by(|left, right| {
        left
          .off_ray
          .total_cmp(&right.off_ray)
          .then(left.distance.total_cmp(&right.distance))
      })
      .map(|candidate| candidate.target)
  }
}
