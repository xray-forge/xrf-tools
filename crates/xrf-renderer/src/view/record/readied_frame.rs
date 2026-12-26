/// State of a readied view frame: the pick's readback, whether the pick ignores translucent surfaces, and whether this
/// view records the scene's own work, the light faces, as the first of its views to ready a frame.
pub(crate) struct ReadiedFrame {
  pub pick_slot: Option<usize>,
  pub is_pick_through: bool,
  pub is_scene_recorder: bool,
}
