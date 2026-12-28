use xrf_math::glam::Vec3;

use crate::read::find::game_goto_object::GameGotoObject;
use crate::read::game_object_reference::GameObjectReference;

/// Result of a `goto` read; the object is `None` when unknown.
#[derive(Clone, Debug, PartialEq)]
pub struct GameGotoReport {
  pub(crate) target: GameObjectReference,
  /// Name of the actor's level; `None` when none.
  pub(crate) actor_level: Option<String>,
  pub(crate) object: Option<GameGotoObject>,
}

impl GameGotoReport {
  /// Returns the object when the view can move to it, else the reason: an unknown object, or a level other than the
  /// actor's, the only one shown.
  pub fn find_shown(&self) -> Result<&GameGotoObject, String> {
    let Some(object) = &self.object else {
      return Err(self.target.describe_missing());
    };

    if object.level != self.actor_level {
      return Err(format!(
        "{} {} stands on {}, not on the actor's {}: only the actor's level is shown",
        object.id,
        object.name,
        Self::describe_level(object.level.as_deref()),
        Self::describe_level(self.actor_level.as_deref())
      ));
    }

    Ok(object)
  }

  /// Describes the place of the object and its holder.
  pub fn describe_place(&self, object: &GameGotoObject) -> Vec<String> {
    let position: Vec3 = object.position;
    let mut lines: Vec<String> = vec![format!(
      "{} {} stands at x {:.1} y {:.1} z {:.1}",
      object.id, object.name, position.x, position.y, position.z
    )];

    if let Some(holder) = &object.holder {
      lines.push(format!(
        "It is held by {}: shown where its holder stands",
        holder.describe()
      ));
    }

    lines
  }

  fn describe_level(level: Option<&str>) -> String {
    level.map_or_else(|| String::from("no level"), |level| format!("level {level}"))
  }
}
