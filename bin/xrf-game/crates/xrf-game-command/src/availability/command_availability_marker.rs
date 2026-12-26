use crate::availability::command_availability::CommandAvailability;
use crate::availability::command_availability_seal::CommandAvailabilitySeal;

/// Command availability as a type, `Release` or `Development`, named by a declaration's `Availability`.
///
/// A caller requires a level by a trait bound, as `CommandDeclaration::create_release_line` does, so the compiler
/// refuses a command of another level. The trait is sealed to these two types.
pub trait CommandAvailabilityMarker: CommandAvailabilitySeal {
  /// Matching availability value, for help and the game's description.
  const AVAILABILITY: CommandAvailability;
}
