use serde::Serialize;

/// Which runs may run a command, as engines mark a console command development-only: every run runs `Release`
/// commands, and only a development run runs `Development` ones. A declaration states it by type, as its marker
/// (`CommandAvailabilityMarker`), and its signature carries the marker's value, which help and the game's description
/// read. Orthogonal to exposure. Written by its lowercase name (`release`), as the game's description names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CommandAvailability {
  /// In every run, the release build players get included: saving, loading, quitting, the menu, settings, help,
  /// pausing, taking window input back.
  Release,
  /// In development runs only: a cheat or debug act that changes the game, such as spawning, giving, noclip, moving
  /// time or travelling, and a development tool, such as panels, drawing, timings, inspection and status reads.
  Development,
}
