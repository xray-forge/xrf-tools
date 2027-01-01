use serde::Serialize;
use xray_spawn::{AlifeObjectInherited, AlifeObjectSpaceRestrictor};

use crate::objects::{LevelObjectDestination, LevelObjectShape, LevelObjectSources, LevelRestriction};

/// Logic volume: shapes, restriction, and a level changer's destination.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelObjectVolume {
  /// Shapes in renderer space relative to the object; empty when the spawn gives none.
  pub shapes: Vec<LevelObjectShape>,
  pub restriction: LevelRestriction,
  /// Where a level changer leads.
  pub destination: Option<LevelObjectDestination>,
}

impl LevelObjectVolume {
  /// Returns the volume of a spawned object of `sources`; `None` unless it is a smart terrain, restrictor, team
  /// base, anomalous or torrid zone, level changer or ladder.
  pub(crate) fn of(inherited: &AlifeObjectInherited, sources: &LevelObjectSources<'_>) -> Option<Self> {
    let (restrictor, destination): (&AlifeObjectSpaceRestrictor, Option<&String>) = match inherited {
      AlifeObjectInherited::SeSmartTerrain(terrain) => (&terrain.base.base, None),
      AlifeObjectInherited::ClearSkySeSmartTerrain(terrain) => (&terrain.base.base, None),
      AlifeObjectInherited::ClearSkySeSimFaction(faction) => (&faction.base.base, None),
      AlifeObjectInherited::CseAlifeSpaceRestrictor(restrictor) => (restrictor, None),
      AlifeObjectInherited::CseAlifeTeamBaseZone(zone) => (&zone.base, None),
      AlifeObjectInherited::CseAlifeAnomalousZone(zone) => (&zone.base.base.base, None),
      AlifeObjectInherited::CseAlifeTorridZone(zone) => (&zone.base.base, None),
      AlifeObjectInherited::SeLevelChanger(changer) => (&changer.base, Some(&changer.dest_level_name)),
      AlifeObjectInherited::CseAlifeObjectClimable(climable) => {
        return Some(Self {
          shapes: climable.base.shape.iter().map(LevelObjectShape::from).collect(),
          restriction: LevelRestriction::None,
          destination: None,
        });
      }
      _ => return None,
    };

    Some(Self {
      shapes: restrictor.shape.iter().map(LevelObjectShape::from).collect(),
      restriction: restrictor.restrictor_type.into(),
      destination: destination.map(|level| LevelObjectDestination::of(level, sources)),
    })
  }
}
