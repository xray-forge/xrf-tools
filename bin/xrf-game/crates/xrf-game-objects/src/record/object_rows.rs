use crate::record::object_ammo::ObjectAmmo;
use crate::record::object_box::ObjectBox;
use crate::record::object_creature::ObjectCreature;
use crate::record::object_item::ObjectItem;
use crate::record::object_schedule::ObjectSchedule;
use crate::record::object_trader::ObjectTrader;
use crate::record::object_visual::ObjectVisual;
use crate::record::object_weapon::ObjectWeapon;

/// Rows that a placed object starts a new game with, one for each table that holds it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjectRows {
  pub creature: Option<ObjectCreature>,
  pub visual: Option<ObjectVisual>,
  pub ammo: Option<ObjectAmmo>,
  pub item: Option<ObjectItem>,
  pub weapon: Option<ObjectWeapon>,
  pub inventory_box: Option<ObjectBox>,
  pub trader: Option<ObjectTrader>,
  pub schedule: Option<ObjectSchedule>,
}
