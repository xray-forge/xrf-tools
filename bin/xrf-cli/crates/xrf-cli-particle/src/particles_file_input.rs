use clap::ArgMatches;
use xray_particles::ParticlesFile;
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::CommandInput;
use xrf_error::XrfResult;

/// Input of the commands that read one particle library, `particles.xr`.
pub(crate) struct ParticlesFileInput;

impl ParticlesFileInput {
  /// Returns the input shared by those commands.
  pub(crate) fn input() -> CommandInput {
    CommandInput::path("Path to the particle library, particles.xr")
  }

  /// Reads the particle library a command names.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not a particle library.
  pub(crate) fn open(matches: &ArgMatches) -> XrfResult<ParticlesFile> {
    ParticlesFile::read_from_path(InputArgument::of(matches))
  }
}
