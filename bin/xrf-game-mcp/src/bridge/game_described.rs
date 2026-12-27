use serde_json::Value;
use xrf_game_wire::{GameDescription, GameDescriptionDigest};

/// Game's description with its digest, which tells whether a driven game must be asked for its own description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameDescribed {
  /// Interfaces the game offers, of which the bridge lists the command line, the console commands and the reads.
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
  /// The format version is read first, as a description in another format need not read as this one.
  ///
  /// # Errors
  ///
  /// Returns the reason when `written` is no description or has another format version than this bridge reads.
  pub fn read(written: Value) -> Result<GameDescription, String> {
    let format: Option<u64> = written["format_version"].as_u64();

    if let Some(format) = format.filter(|format| *format != u64::from(GameDescription::FORMAT_VERSION)) {
      return Err(format!(
        "it is in format {format}, and this bridge reads {}",
        GameDescription::FORMAT_VERSION
      ));
    }

    serde_json::from_value(written).map_err(|error| format!("it is no description: {error}"))
  }

  /// Reads the description in a `describe` answer; the run level beside it is taken from elsewhere.
  ///
  /// # Errors
  ///
  /// Returns the reason when [`Self::read`] would.
  pub fn read_answer(mut written: Value) -> Result<GameDescription, String> {
    Self::read(written.get_mut("description").map(Value::take).unwrap_or_default())
  }

  /// Returns whether `digest` differs from the digest of `described`, or nothing is described.
  pub fn is_other(described: Option<&Self>, digest: GameDescriptionDigest) -> bool {
    described.is_none_or(|described| described.digest != digest)
  }
}
