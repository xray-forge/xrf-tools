use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;

/// What a picked cluster and place were part of: its slot's part, and the place's instance where it is a mesh's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticPick {
  pub info: StaticSlotInfo,
  pub instance: Option<u32>,
}
