use serde::Serialize;
use xray_level::LevelPsStaticPlacement;
use xrf_collections::BTreeMap;

/// One particle effect placed on a level, with its number of placements.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelPsStaticEffect {
  /// Name of the effect, a definition in `particles.xr`, so it is text and not a file reference.
  pub name: String,
  pub placements: usize,
  /// Number of placements that only some multiplayer modes load, never a single-player game.
  pub restricted: usize,
}

impl ArchiveLevelPsStaticEffect {
  /// Counts the placements of every effect on a level, in name order.
  pub fn of_all(placements: &[LevelPsStaticPlacement]) -> Vec<Self> {
    let mut counted: BTreeMap<&str, (usize, usize)> = BTreeMap::new();

    for placement in placements {
      let entry: &mut (usize, usize) = counted.entry(placement.effect.as_str()).or_default();

      entry.0 += 1;

      if !placement.is_every_game_type() {
        entry.1 += 1;
      }
    }

    counted
      .into_iter()
      .map(|(name, (placements, restricted))| Self {
        name: name.to_owned(),
        placements,
        restricted,
      })
      .collect()
  }
}
