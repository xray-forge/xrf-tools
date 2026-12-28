use serde::Serialize;
use xray_level::LevelGameRPoint;
use xrf_collections::BTreeMap;

/// One kind of respawn point of a level, with its number of points.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelGameSpawn {
  /// Name of the kind, absent when the engine has none.
  pub label: Option<String>,
  /// Kind as stored, since a file may hold one without a name.
  pub kind: u8,
  pub points: usize,
  /// Number of points of this kind that name a spawn preset, which only item points do.
  pub profiled: usize,
}

impl ArchiveLevelGameSpawn {
  /// Counts the respawn points of a level by kind, in the engine's numeric order.
  pub fn of_all(rpoints: &[LevelGameRPoint]) -> Vec<Self> {
    let mut counted: BTreeMap<u8, (usize, usize)> = BTreeMap::new();

    for rpoint in rpoints {
      let entry: &mut (usize, usize) = counted.entry(rpoint.kind).or_default();

      entry.0 += 1;

      if !rpoint.profile.is_empty() {
        entry.1 += 1;
      }
    }

    counted
      .into_iter()
      .map(|(kind, (points, profiled))| Self {
        label: rpoints
          .iter()
          .find(|rpoint| rpoint.kind == kind)
          .and_then(LevelGameRPoint::get_kind_label)
          .map(ToOwned::to_owned),
        kind,
        points,
        profiled,
      })
      .collect()
  }
}
