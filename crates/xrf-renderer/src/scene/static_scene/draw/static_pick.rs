use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;

/// Result of picking a cluster and place: the slot's origin, and the instance when it is a mesh's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticPick {
  pub info: StaticSlotInfo,
  pub instance: Option<u32>,
}
