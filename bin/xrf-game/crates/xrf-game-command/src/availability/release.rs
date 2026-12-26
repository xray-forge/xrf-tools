use crate::availability::command_availability::CommandAvailability;
use crate::availability::command_availability_marker::CommandAvailabilityMarker;
use crate::availability::command_availability_seal::CommandAvailabilitySeal;

/// Marker of a command that every run holds, which the game's menu, windows and player keys may send.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Release;

impl CommandAvailabilitySeal for Release {}

impl CommandAvailabilityMarker for Release {
  const AVAILABILITY: CommandAvailability = CommandAvailability::Release;
}
