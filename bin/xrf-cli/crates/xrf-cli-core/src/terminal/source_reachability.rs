use xrf_output::OutputOptions;
use xrf_vfs::{XrayPathCollision, XrayShadowingEntry};

/// Prints the files a set of sources cannot reach and the paths it holds more than once, alike for every command.
///
/// The reported shapes are [`XrayPathCollision`] and the override listing.
pub struct SourceReachability;

impl SourceReachability {
  /// Most entries of a listing printed before the rest are only counted.
  pub const PRINT_LIMIT: usize = 40;

  /// Warns about files a source holds but cannot reach, printing at most [`Self::PRINT_LIMIT`] of them.
  ///
  /// They are always reported: an override is how a patch works, but an unreachable file is an authoring mistake.
  pub fn print_collisions(output: &OutputOptions, collisions: &[XrayPathCollision]) {
    if collisions.is_empty() {
      return;
    }

    xrf_output::warning!(
      output,
      "{} file(s) cannot be reached, another file of the same source claims their path:",
      collisions.len()
    );

    for collision in collisions.iter().take(Self::PRINT_LIMIT) {
      xrf_output::warning!(
        output,
        "  {} is unreachable, {} answers '{}'",
        collision.unreachable,
        collision.kept,
        collision.logical_path
      );
    }

    if collisions.len() > Self::PRINT_LIMIT {
      xrf_output::warning!(
        output,
        "  ... {} more not printed",
        collisions.len() - Self::PRINT_LIMIT
      );
    }
  }

  /// Prints the engine paths that several copies in the sources share, at most [`Self::PRINT_LIMIT`] of them.
  pub fn print_overrides(output: &OutputOptions, overrides: &[XrayShadowingEntry]) {
    if overrides.is_empty() {
      return;
    }

    let hidden: usize = overrides.iter().map(|entry| entry.shadowed.len()).sum();

    xrf_output::info!(
      output,
      "{} path(s) are held more than once, burying {hidden} cop(ies):",
      overrides.len()
    );

    for entry in overrides.iter().take(Self::PRINT_LIMIT) {
      xrf_output::info!(
        output,
        "  '{}' answers from {}, hiding {} cop(ies)",
        entry.get_logical_path(),
        entry.get_asset().format_container(),
        entry.shadowed.len()
      );
    }

    if overrides.len() > Self::PRINT_LIMIT {
      xrf_output::info!(output, "  ... {} more not printed", overrides.len() - Self::PRINT_LIMIT);
    }
  }
}
