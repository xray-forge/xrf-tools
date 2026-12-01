use serde::Serialize;
use xrf_game_objects::ObjectId;

use crate::read::game_id_number::GameIdNumber;

/// An object the find read found, as it copies it from the registry: who it is, the graph level it stands on and
/// whether that is the actor's, whether it is online, where it stands in engine space, and how far from the actor it
/// stands where on the actor's level.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameFindRow {
  /// Its id, as `inspect` and `goto` take it.
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub id: ObjectId,
  /// Its name.
  pub name: String,
  /// Its config section.
  pub section: String,
  /// Its class, as X-Ray names it.
  pub class: &'static str,
  /// Its story id, null where it has none.
  pub story_id: Option<u32>,
  /// The graph level it stands on, null where it stands on none.
  pub level: Option<u8>,
  /// Whether it stands on the actor's level.
  pub is_on_actor_level: bool,
  /// Whether it is online.
  pub is_online: bool,
  /// Where it stands, in metres.
  pub position_m: [f32; 3],
  /// How far from the actor it stands, in metres; null for one on another level.
  pub distance_m: Option<f32>,
}

impl GameFindRow {
  /// The line it is listed as: its id, name, section and class, then how far off it stands on the actor's level, or
  /// which level it stands on and where.
  pub(crate) fn describe(&self) -> String {
    let online: &str = if self.is_online { ", online" } else { "" };
    let place: String = match self.distance_m {
      Some(distance) => format!("{distance:.1} m off"),
      None => {
        let [x, y, z] = self.position_m;
        let level: String = self
          .level
          .map_or_else(|| String::from("no level"), |level| format!("level {level}"));

        format!("on {level} at x {x:.1} y {y:.1} z {z:.1}")
      }
    };

    format!(
      "{} {}: {}, class {}{online}, {place}",
      self.id, self.name, self.section, self.class
    )
  }
}
