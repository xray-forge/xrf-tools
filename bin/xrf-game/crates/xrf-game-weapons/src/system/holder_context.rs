use xrf_game_contract::{Shot, ViewState};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{RandomStreams, RowMut};

use crate::event::weapon_event::WeaponEvent;
use crate::inventory::holder_inventory::HolderInventory;
use crate::system::weapon_shooter::WeaponShooter;

/// What one holder's share of a firearms step reads and writes besides the holder's own state: the registry's rows,
/// the random streams, the holders' inventory, the holder, how it moves, its view where it has one, and where its
/// events and shots go.
pub(crate) struct HolderContext<'a> {
  pub(crate) objects: &'a mut ObjectRegistry,
  pub(crate) random: &'a mut RandomStreams,
  pub(crate) inventory: &'a mut dyn HolderInventory,
  pub(crate) holder: ObjectId,
  pub(crate) shooter: WeaponShooter,
  /// The look the holder's recoil turns; `None` for a holder with no view of its own, which never kicks.
  pub(crate) view: Option<RowMut<'a, ViewState>>,
  pub(crate) events: &'a mut Vec<WeaponEvent>,
  pub(crate) shots: &'a mut Vec<Shot>,
}
