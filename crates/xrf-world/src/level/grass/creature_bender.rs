/// State kept for a creature bending the grass between frames, as in `CMovementManager`: its slot (`grassbender_id`)
/// and the frame of its next check (`grassbender_frame`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CreatureBender {
  pub slot: Option<usize>,
  pub next_check: u64,
}
