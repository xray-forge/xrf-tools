use serde::Serialize;

/// Runs that may run a command, serialized by lowercase name (`release`).
///
/// A declaration states it as a type, `CommandAvailabilityMarker`, and its signature carries this value. It is
/// independent of exposure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CommandAvailability {
  /// Every run, release builds included: saving, loading, quitting, the menu, settings, help, pausing, taking window
  /// input back.
  Release,
  /// Development runs only: cheats and debug acts that change the game, such as spawning, noclip or travelling, and
  /// development tools, such as panels, drawing, timings and status reads.
  Development,
}
