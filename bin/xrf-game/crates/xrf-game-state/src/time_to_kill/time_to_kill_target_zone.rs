/// Zone of a body that is shot at, with the bones that hits on it land on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TimeToKillTargetZone<'a> {
  /// Name of the zone; `None` for hits on no bone, in a game that defines no zones.
  pub(crate) name: Option<&'a str>,
  /// Bones, `None` standing for a hit on none.
  pub(crate) bones: Vec<Option<&'a str>>,
}
