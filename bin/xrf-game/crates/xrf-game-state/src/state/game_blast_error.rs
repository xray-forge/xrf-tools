use std::fmt;

use xrf_math::glam::Vec3;

/// Reason a blast is refused, changing nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum GameBlastError {
  /// No section of that name says how it explodes.
  NoBlast { section: String },
  /// The place lies outside the physics world's frame.
  OutsidePhysics { position: Vec3 },
}

impl fmt::Display for GameBlastError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoBlast { section } => write!(formatter, "section '{section}' does not explode"),
      Self::OutsidePhysics { position } => write!(formatter, "{position} lies outside the physics world"),
    }
  }
}
