use std::borrow::Cow;
use std::f64::consts::{PI, TAU};

use serde_json::{Map, Value};
use xrf_spawn::AlifeObject;

use crate::verify::game_spawn_verifier::GameSpawnVerifier;

/// Compares two entities field by field, by the names their JSON form gives them, which spells out every class alike.
pub(super) struct GameSpawnEntityComparer;

impl GameSpawnEntityComparer {
  /// A creature's timestamp, uninitialised in its update packet, as are the flags beside it.
  const TIMESTAMP: &'static str = "updateTimestamp";
  const FLAGS: &'static str = "updateFlags";

  /// The other members an update packet holds uninitialised: the physics state of what has no body yet, a weapon's
  /// zoom, and the actor's weapon, which `CSE_ALifeCreatureActor` writes but never sets.
  const UNINITIALIZED: [&'static str; 3] = ["updateState", "updateZoom", "updateWeapon"];

  /// An entity's place in its spawn, which follows from the entities before it.
  const SPAWN_ID: &'static str = "spawnId";

  /// An entity's turn, its angles in radians: one a whole turn apart is the same.
  const DIRECTION: &'static str = "direction";

  /// Names the first field of `entity` that is another in `other`, or none where the game starts them alike. Where
  /// `is_placement_held`, their placement was held otherwise, and where each stands and turns is no difference.
  pub(super) fn compare(entity: &AlifeObject, other: &AlifeObject, is_placement_held: bool) -> Option<String> {
    let placed: Cow<'_, AlifeObject> = if is_placement_held {
      let mut placed: AlifeObject = entity.clone();

      placed.header.position = other.header.position;
      placed.header.direction = other.header.direction;

      Cow::Owned(placed)
    } else {
      Cow::Borrowed(entity)
    };

    if *placed == *other {
      return None;
    }

    match (serde_json::to_value(&*placed), serde_json::to_value(other)) {
      (Ok(entity), Ok(other)) => Self::find_field(&entity, &other).map(|field| format!("its {field} is another")),
      (Err(error), _) | (_, Err(error)) => Some(error.to_string()),
    }
  }

  /// The path of the first field differing between two values, empty where they differ themselves.
  fn find_field(value: &Value, other: &Value) -> Option<String> {
    match (value, other) {
      (Value::Object(fields), Value::Object(others)) => fields
        .keys()
        .chain(others.keys().filter(|name| !fields.contains_key(*name)))
        .filter(|name| !Self::is_left_to_chance(fields, name))
        .find_map(|name| {
          let (value, other) = (
            fields.get(name).unwrap_or(&Value::Null),
            others.get(name).unwrap_or(&Value::Null),
          );

          if name == Self::DIRECTION && Self::is_one_turn(value, other) {
            return None;
          }

          let field: String = Self::find_field(value, other)?;

          Some(if field.is_empty() {
            name.clone()
          } else {
            format!("{name}.{field}")
          })
        }),
      (Value::Array(items), Value::Array(others)) if items.len() == others.len() => items
        .iter()
        .zip(others)
        .find_map(|(item, other)| Self::find_field(item, other)),
      (Value::String(text), Value::String(other)) => (!text.lines().eq(other.lines())).then(String::new),
      (Value::Number(number), Value::Number(other)) if number.is_f64() && other.is_f64() => {
        let distance: f64 = (number.as_f64()? - other.as_f64()?).abs();

        (distance > GameSpawnVerifier::TOLERANCE).then(String::new)
      }
      _ => (value != other).then(String::new),
    }
  }

  /// Whether two vectors of angles turn alike.
  fn is_one_turn(angles: &Value, others: &Value) -> bool {
    let (Some(angles), Some(others)) = (angles.as_object(), others.as_object()) else {
      return false;
    };

    angles.iter().all(|(axis, angle)| {
      let (Some(angle), Some(other)) = (angle.as_f64(), others.get(axis).and_then(Value::as_f64)) else {
        return false;
      };

      ((angle - other + PI).rem_euclid(TAU) - PI).abs() <= GameSpawnVerifier::TOLERANCE
    })
  }

  fn is_left_to_chance(fields: &Map<String, Value>, name: &str) -> bool {
    name == Self::SPAWN_ID
      || name == Self::TIMESTAMP
      || (name == Self::FLAGS && fields.contains_key(Self::TIMESTAMP))
      || Self::UNINITIALIZED.contains(&name)
  }
}
