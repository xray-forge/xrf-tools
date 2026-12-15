/// Which builds hold a command, as engines mark a console command a cheat or development-only: a shipping build
/// registers only `Shipping` commands, so the game players get carries no cheat to unlock. Every declaration states
/// one; a closure's command has none until it is declared. Orthogonal to exposure: the bridge runs only beside a
/// development build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommandAvailability {
  /// In every build, the shipping build players get included: saving, loading, quitting, the menu, settings, help.
  Shipping,
  /// In cheat-enabled and development builds: a cheat or debug act that changes the game, such as spawning, giving,
  /// noclip, moving time or travelling.
  Cheat,
  /// In development builds only: a development tool, such as panels, drawing, timings, inspection and status reads.
  Development,
}
