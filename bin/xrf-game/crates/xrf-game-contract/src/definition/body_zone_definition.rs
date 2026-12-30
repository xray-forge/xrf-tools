use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::body_zone_kind::BodyZoneKind;

/// Zone of a body, such as its head, which definitions name in place of its bones. A bone may be in several zones.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq, Serialize)]
#[definition(kind = BodyZoneKind)]
pub struct BodyZoneDefinition {
  /// Bones of the zone, in any case. A model that lacks some of them has a smaller zone.
  pub bones: Vec<String>,
}
