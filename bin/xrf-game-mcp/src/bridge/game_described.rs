use serde_json::Value;
use xrf_game_wire::{GameDescription, GameDescriptionDigest};

/// A game's description as the bridge lists its tools from it, with its digest, so a game whose `ready` event or attach
/// file names another digest is asked for its own (`describe`) and one naming the same is not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameDescribed {
  /// What the game offers: its command line and its console's commands, those offered as tools among them.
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

  /// The description `written` holds, as `help --json` prints it and `describe` answers it.
  ///
  /// # Errors
  ///
  /// Refuses what is no description, and one in a format version other than the one this bridge reads.
  pub fn read(written: Value) -> Result<GameDescription, String> {
    let description: GameDescription =
      serde_json::from_value(written).map_err(|error| format!("it is no description: {error}"))?;

    if description.format_version != GameDescription::FORMAT_VERSION {
      return Err(format!(
        "it is in format {}, and this bridge reads {}",
        description.format_version,
        GameDescription::FORMAT_VERSION
      ));
    }

    Ok(description)
  }

  /// Whether a game telling `digest` describes something else: a digest other than this one's. A game telling none is
  /// older than its description and can answer no `describe`, so it is taken as described.
  pub fn is_other(described: Option<&Self>, digest: Option<GameDescriptionDigest>) -> bool {
    digest.is_some_and(|digest| described.is_none_or(|described| described.digest != digest))
  }
}
