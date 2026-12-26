/// Id of a playing voice: its slot in the mixer's pool and that slot's use count, so a command for an ended voice never
/// reaches the next one in the slot.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct AudioVoiceId {
  pub(crate) slot: u32,
  pub(crate) generation: u32,
}
