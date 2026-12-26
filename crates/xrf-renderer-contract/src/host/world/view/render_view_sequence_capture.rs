/// State of a sequence capture in a viewport's frame; the scene's sound follows the sequence from its start.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderViewSequenceCapture {
  /// First frame of the sequence.
  Starting,
  /// Later frame, or a frame drawn while the clock is held for read-back.
  Drawing,
}
