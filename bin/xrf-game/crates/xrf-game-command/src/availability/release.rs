use crate::availability::command_availability::CommandAvailability;
use crate::availability::command_availability_marker::CommandAvailabilityMarker;
use crate::availability::command_availability_seal::CommandAvailabilitySeal;

/// A command every run holds, release included (`type Availability = Release;`): one the game's menu, its windows and
/// the player's keys may send.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Release;

impl CommandAvailabilitySeal for Release {}

impl CommandAvailabilityMarker for Release {
  const AVAILABILITY: CommandAvailability = CommandAvailability::Release;
}
