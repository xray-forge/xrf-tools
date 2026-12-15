use crate::availability::command_availability::CommandAvailability;
use crate::availability::command_availability_seal::CommandAvailabilitySeal;

/// A command's availability as a type, `Release` or `Development`, which a declaration names as its `Availability`, so
/// a caller can require a level by a trait bound (`CommandDeclaration::create_release_line`) and the compiler, Clippy
/// and rust-analyzer refuse a call the level does not allow. Sealed: these two are its only implementations.
pub trait CommandAvailabilityMarker: CommandAvailabilitySeal {
  /// The availability it stands for, as help and the game's description write it.
  const AVAILABILITY: CommandAvailability;
}
