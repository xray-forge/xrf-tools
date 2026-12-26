/// Frame of a sequence to read back: its index among them, its sample in a reference sequence, and its scene time in
/// seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SequenceFrame {
  pub index: u32,
  pub sample: Option<u32>,
  pub time: f64,
}
