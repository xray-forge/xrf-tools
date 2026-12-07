/// One frame of a sequence as its file was read: the name the list gives it, its DDS bytes, and the largest levels
/// dropped from it, as the engine loads each frame coarser by its own name.
pub(crate) struct TextureSequenceFrame {
  pub name: String,
  pub bytes: Vec<u8>,
  pub dropped_levels: u32,
}
