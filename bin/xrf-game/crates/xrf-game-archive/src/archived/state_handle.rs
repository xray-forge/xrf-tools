use xrf_error::XrfResult;

use crate::archived::archived::Archived;
use crate::archived::state_writer::StateWriter;
use crate::encoding::state_reader::StateReader;

/// An engine object the game's state holds by the engine's number, as a walker's physics controller. The number means
/// nothing outside the engine's world, so a save and the digest keep only whether one is held; a load reads a held one
/// back unbound, for the game to make again in its own world before anything steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StateHandle<H> {
  #[default]
  None,
  Bound(H),
  /// Held when saved and not yet made again: what a load reads a held handle as.
  Unbound,
}

impl<H: Copy> StateHandle<H> {
  /// The engine's handle, when one is bound.
  pub fn get(&self) -> Option<H> {
    match self {
      Self::Bound(handle) => Some(*handle),
      Self::None | Self::Unbound => None,
    }
  }

  /// Takes the handle out, leaving none held, and returns the engine's handle when one was bound.
  pub fn take(&mut self) -> Option<H> {
    std::mem::take(self).get()
  }

  /// Whether one is held, bound or waiting to be made again.
  pub fn is_held(&self) -> bool {
    !matches!(self, Self::None)
  }

  /// Whether one is held that a load has not yet made again.
  pub fn is_unbound(&self) -> bool {
    matches!(self, Self::Unbound)
  }
}

impl<H> Archived for StateHandle<H> {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    (!matches!(self, Self::None)).write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    Ok(if bool::read(reader)? { Self::Unbound } else { Self::None })
  }
}
