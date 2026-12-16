use serde::Serialize;
use xrf_game_objects::ObjectId;

use crate::read::game_id_number::GameIdNumber;

/// Found object: identity, graph level and whether it is the actor's, online state, engine-space position, and actor
/// distance on the actor's level.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameFindRow {
  /// Id, as `inspect` and `goto` take it.
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub(crate) id: ObjectId,
  /// Name.
  pub(crate) name: String,
  /// Config section.
  pub(crate) section: String,
  /// X-Ray class name.
  pub(crate) class: &'static str,
  /// Story id; null when none.
  pub(crate) story_id: Option<u32>,
  /// Graph level; null when none.
  pub(crate) level: Option<u8>,
  /// Whether it is on the actor's level.
  pub(crate) is_on_actor_level: bool,
  /// Whether it is online.
  pub(crate) is_online: bool,
  /// Position in metres.
  pub(crate) position_m: [f32; 3],
  /// Distance from the actor in metres; null on another level.
  pub(crate) distance_m: Option<f32>,
}

impl GameFindRow {
  /// Describes the row: id, name, section and class, then actor distance or its level and position.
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
