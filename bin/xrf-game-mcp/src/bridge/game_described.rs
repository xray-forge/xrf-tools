use serde_json::Value;
use xrf_game_wire::{GameDescribeResult, GameDescription, GameDescriptionDigest};

/// Game's description with its digest, which tells whether a driven game must be asked for its own description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameDescribed {
  /// Command line, console commands and reads the game offers.
  pub description: GameDescription,
  /// Digest of the description, as the game reports it.
  pub digest: GameDescriptionDigest,
}

impl GameDescribed {
  /// Creates the pair from `description`, computing its digest.
  pub fn new(description: GameDescription) -> Self {
    Self {
      digest: GameDescriptionDigest::of(&description),
      description,
    }
  }

  /// Reads a description as `help --json` prints it.
  ///
  /// # Errors
  ///
  /// Returns the reason when `written` is no description or has another format version than this bridge reads.
  pub fn read(written: Value) -> Result<GameDescription, String> {
    Self::check_format(serde_json::from_value(written).map_err(|error| format!("it is no description: {error}"))?)
  }

  /// Reads the description in a `describe` answer; the run level beside it is taken from elsewhere.
  ///
  /// # Errors
  ///
  /// Returns the reason when [`Self::read`] would.
  pub fn read_answer(written: Value) -> Result<GameDescription, String> {
    let answer: GameDescribeResult =
      serde_json::from_value(written).map_err(|error| format!("it is no description: {error}"))?;

    Self::check_format(answer.description)
  }

  /// Returns whether `digest` differs from the digest of `described`, or nothing is described.
  pub fn is_other(described: Option<&Self>, digest: GameDescriptionDigest) -> bool {
    described.is_none_or(|described| described.digest != digest)
  }

  /// Returns `description`, refusing a format version this bridge does not read.
  fn check_format(description: GameDescription) -> Result<GameDescription, String> {
    if description.format_version != GameDescription::FORMAT_VERSION {
      return Err(format!(
        "it is in format {}, and this bridge reads {}",
        description.format_version,
        GameDescription::FORMAT_VERSION
      ));
    }

    Ok(description)
  }
}
