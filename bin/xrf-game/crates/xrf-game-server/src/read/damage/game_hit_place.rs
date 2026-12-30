use xrf_game_contract::BodyZones;

/// Place of a hit on a body, as the hit log and the damage table name it: the bone and the body zones that hold it.
pub(crate) struct GameHitPlace;

impl GameHitPlace {
  /// Returns the names of the `zones` that hold `bone`; none for a hit on no bone.
  pub(crate) fn list_zones(bone: Option<&str>, zones: &BodyZones) -> Vec<String> {
    bone
      .into_iter()
      .flat_map(|bone| zones.list_of_bone(bone))
      .map(String::from)
      .collect()
  }

  /// Describes `bone` with the names of its `zones`, as `bip01_head (head)`.
  pub(crate) fn describe(bone: &str, zones: &[String]) -> String {
    if zones.is_empty() {
      String::from(bone)
    } else {
      format!("{bone} ({})", zones.join(", "))
    }
  }
}
