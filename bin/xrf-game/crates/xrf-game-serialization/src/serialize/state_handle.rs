use xrf_error::XrfResult;

use crate::encoding::state_reader::StateReader;
use crate::serialize::state_serialize::StateSerialize;
use crate::serialize::state_writer::StateWriter;

/// Engine object that the game's state holds by the engine's number, such as a walker's physics controller.
///
/// The number has no meaning outside the running engine, so a save and the digest keep only whether a handle is held. A
/// load reads a held one as [`Self::Unbound`], and the game must create the object again before the next step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StateHandle<H> {
  #[default]
  None,
  Bound(H),
  /// Held handle after a load, whose object is not created yet.
  Unbound,
}

impl<H: Copy> StateHandle<H> {
  /// Returns the engine's handle when one is bound.
  pub fn get(&self) -> Option<H> {
    match self {
      Self::Bound(handle) => Some(*handle),
      Self::None | Self::Unbound => None,
    }
  }

  /// Removes the handle and returns it when it was bound.
  pub fn take(&mut self) -> Option<H> {
    std::mem::take(self).get()
  }

  /// Returns whether a handle is held, bound or not.
  pub fn is_held(&self) -> bool {
    !matches!(self, Self::None)
  }

  /// Returns whether a handle is held but its object is not created yet.
  pub fn is_unbound(&self) -> bool {
    matches!(self, Self::Unbound)
  }
}

impl<H> StateSerialize for StateHandle<H> {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    (!matches!(self, Self::None)).write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    Ok(if bool::read(reader)? { Self::Unbound } else { Self::None })
  }
}
