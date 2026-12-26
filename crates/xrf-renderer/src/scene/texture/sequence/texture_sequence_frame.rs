/// Frame of a sequence as read: its name in the list, its DDS bytes, and the levels to drop, which the engine decides
/// by the frame's own name.
pub(crate) struct TextureSequenceFrame {
  pub name: String,
  pub bytes: Vec<u8>,
  pub dropped_levels: u32,
}
