use clap::ArgMatches;
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::CommandInput;
use xrf_error::XrfResult;
use xrf_particles::ParticlesFile;

/// A `particles.xr` as a command's input: what opening a particle library takes.
pub(crate) struct ParticlesFileInput;

impl ParticlesFileInput {
  /// The input every command reading one particle library states.
  pub(crate) fn input() -> CommandInput {
    CommandInput::path("Path to the particle library, particles.xr")
  }

  /// Reads the particle library a command names.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is no particle library.
  pub(crate) fn open(matches: &ArgMatches) -> XrfResult<ParticlesFile> {
    ParticlesFile::read_from_path(InputArgument::of(matches))
  }
}
