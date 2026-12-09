/// Which of a sequence's frames is read back: its place among them, its sample where a reference draws it at several,
/// and the scene's seconds it is drawn at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SequenceFrame {
  pub index: u32,
  pub sample: Option<u32>,
  pub time: f64,
}
