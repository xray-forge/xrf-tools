/// Frame of a sequence as read: its name in the list and its DDS bytes.
pub(crate) struct TextureSequenceFrame {
  pub name: String,
  pub bytes: Vec<u8>,
}
