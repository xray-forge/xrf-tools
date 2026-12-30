use xrf_game_definition::DefinitionReference;

use crate::definition::body_zone_kind::BodyZoneKind;

/// Bones that one entry of a definition covers, such as an armour plate: those of its zones and those it names itself.
#[derive(Debug)]
pub struct BoneGroup<'a> {
  pub zones: &'a [DefinitionReference<BodyZoneKind>],
  /// Bones named beside the zones, to which [`BodyZones::fill`](crate::BodyZones::fill) adds those of the zones.
  pub bones: &'a mut Vec<String>,
}
