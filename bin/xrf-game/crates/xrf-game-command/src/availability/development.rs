use crate::availability::command_availability::CommandAvailability;
use crate::availability::command_availability_marker::CommandAvailabilityMarker;
use crate::availability::command_availability_seal::CommandAvailabilitySeal;

/// A command only a development run holds (`type Availability = Development;`): a cheat, a debug act or a development
/// tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Development;

impl CommandAvailabilitySeal for Development {}

impl CommandAvailabilityMarker for Development {
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;
}
