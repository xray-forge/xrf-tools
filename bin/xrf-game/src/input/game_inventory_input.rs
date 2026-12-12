use xrf_game_inventory::{InventoryCommand, InventoryMut};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::input::game_binding_press::GameBindingPress;
use crate::state::game_frame::GameFrame;
use crate::state::game_pose::GamePose;

/// Inventory keys read against the latest frame: use takes the item looked at by the call-of-duty pickup's rule
/// (`CActor::PickupModeUpdate_COD`), drop drops the item in hand, a slot key takes its item in hand or puts it away
/// (`CInventory::Action`'s `kWPN_1` to `kWPN_6`), and a quick use key uses what its quick slot names (`kQUICK_USE_1`
/// to `kQUICK_USE_4`). The loop checks the reach again when it takes.
pub(crate) struct GameInventoryInput;

impl GameInventoryInput {
  /// How far an item may lie off the view ray and still be picked, in metres.
  pub(crate) const RAY_RADIUS: f32 = 1.0;

  /// Returns the inventory command `press` asks in `frame`; `None` for other keys, with nothing looked at, or dropping
  /// with empty hands.
  pub(crate) fn read(press: GameBindingPress, frame: &GameFrame) -> Option<InventoryCommand> {
    let owner: u64 = frame.player.get_raw();

    match press {
      GameBindingPress::Use => Self::find_looked_at(frame).map(|item| InventoryCommand::Take {
        owner,
        item: item.get_raw(),
      }),
      GameBindingPress::Drop => frame.active_item.map(|item| InventoryCommand::Drop {
        owner,
        item: item.get_raw(),
      }),
      GameBindingPress::Slot(slot) => Some(InventoryCommand::Activate { owner, slot }),
      GameBindingPress::QuickUse(slot) => Some(InventoryCommand::UseQuick { owner, slot }),
      // The inventory key opens a screen, which the player layer does.
      GameBindingPress::Movement(_)
      | GameBindingPress::Weapon(_)
      | GameBindingPress::Inventory
      | GameBindingPress::Screenshot => None,
    }
  }

  /// Returns the free-standing takeable item ahead of the eye within the loop's reach and at most `RAY_RADIUS` off the
  /// view ray, the one nearest the ray, then the nearer one.
  pub(crate) fn find_looked_at(frame: &GameFrame) -> Option<ObjectId> {
    let eye: Vec3 = frame.camera.position;
    let forward: Vec3 = frame.camera.get_forward().normalize_or_zero();

    frame
      .poses
      .iter()
      .filter(|pose| pose.is_takeable && pose.holder.is_none())
      .filter_map(|pose: &GamePose| {
        let offset: Vec3 = pose.position - eye;
        let along: f32 = offset.dot(forward);
        let distance: f32 = offset.length();
        let off_ray: f32 = (offset - forward * along).length();

        (along >= 0.0 && distance <= InventoryMut::PICKUP_REACH && off_ray <= Self::RAY_RADIUS)
          .then_some((pose.id, off_ray, distance))
      })
      .min_by(|(_, left_off, left_distance), (_, right_off, right_distance)| {
        left_off
          .total_cmp(right_off)
          .then(left_distance.total_cmp(right_distance))
      })
      .map(|(id, _, _)| id)
  }
}
