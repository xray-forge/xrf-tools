use serde_json::Value;
use xrf_game_wire::{GameDescribeResult, GameDescription, GameDescriptionDigest};

/// A game's description as the bridge lists its tools from it, with its digest, so a game whose `ready` event or attach
/// file names another digest is asked for its own (`describe`) and one naming the same is not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameDescribed {
  /// What the game offers: its command line, its console's commands, those offered as tools among them, and its
  /// reads.
  pub description: GameDescription,
  /// The description's digest, as the game tells it.
  pub digest: GameDescriptionDigest,
}

impl GameDescribed {
  /// `description` with its digest.
  pub fn new(description: GameDescription) -> Self {
    Self {
      digest: GameDescriptionDigest::of(&description),
      description,
    }
  }

  /// The description `written` holds, as `help --json` prints it.
  ///
  /// # Errors
  ///
  /// Refuses what is no description, and one in a format version other than the one this bridge reads.
  pub fn read(written: Value) -> Result<GameDescription, String> {
    Self::check_format(serde_json::from_value(written).map_err(|error| format!("it is no description: {error}"))?)
  }

  /// The description a `describe` answer `written` holds beside the run's level, which the bridge takes from the
  /// game's `ready` event or attach file instead.
  ///
  /// # Errors
  ///
  /// Refuses what [`Self::read`] refuses.
  pub fn read_answer(written: Value) -> Result<GameDescription, String> {
    let answer: GameDescribeResult =
      serde_json::from_value(written).map_err(|error| format!("it is no description: {error}"))?;

    Self::check_format(answer.description)
  }

  /// Whether a game telling `digest` describes something else than `described`: none described, or another digest.
  pub fn is_other(described: Option<&Self>, digest: GameDescriptionDigest) -> bool {
    described.is_none_or(|described| described.digest != digest)
  }

  /// Returns `description`, refusing one in a format version other than the one this bridge reads.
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
