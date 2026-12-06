/// What the level keeps of one creature bending the grass between frames, as `CMovementManager` keeps its
/// `grassbender_id` and `grassbender_frame`: the slot it holds, and the frame it is next checked on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CreatureBender {
  pub slot: Option<usize>,
  pub next_check: u64,
}
