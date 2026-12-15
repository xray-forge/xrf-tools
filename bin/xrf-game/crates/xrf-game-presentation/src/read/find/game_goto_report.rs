use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::read::find::game_goto_object::GameGotoObject;

/// `goto` read result: requested id, actor graph level, and the object, `None` when unknown.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameGotoReport {
  pub(crate) id: ObjectId,
  /// Actor graph level; `None` when none.
  pub(crate) actor_level: Option<u8>,
  pub(crate) object: Option<GameGotoObject>,
}

impl GameGotoReport {
  /// Returns the object when the view can go to it, or why not: unknown id, or shown on a level other than the actor's,
  /// the only one shown.
  pub(crate) fn find_shown(&self) -> Result<&GameGotoObject, String> {
    let Some(object) = &self.object else {
      return Err(format!(
        "No object {}: the registry holds none by that id, or let it go",
        self.id
      ));
    };

    if object.level != self.actor_level {
      return Err(format!(
        "{} {} stands on {}, not on the actor's {}: only the actor's level is shown",
        self.id,
        object.name,
        Self::describe_level(object.level),
        Self::describe_level(self.actor_level)
      ));
    }

    Ok(object)
  }

  /// Describes where the object is shown and what holds it.
  pub(crate) fn describe_place(&self, object: &GameGotoObject) -> Vec<String> {
    let position: Vec3 = object.position;
    let mut lines: Vec<String> = vec![format!(
      "{} {} stands at x {:.1} y {:.1} z {:.1}",
      self.id, object.name, position.x, position.y, position.z
    )];

    if let Some(holder) = &object.holder {
      lines.push(format!(
        "It is held by {}: shown where its holder stands",
        holder.describe()
      ));
    }

    lines
  }

  /// Describes a graph level for a line.
  fn describe_level(level: Option<u8>) -> String {
    level.map_or_else(|| String::from("no level"), |level| format!("level {level}"))
  }
}
