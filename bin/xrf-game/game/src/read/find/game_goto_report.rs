use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::read::find::game_goto_object::GameGotoObject;

/// What the goto read found: the object asked, the graph level the actor stands on, and the object, none where the
/// registry holds no object by that id.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameGotoReport {
  pub id: ObjectId,
  /// The graph level the actor stands on, none where it stands on none.
  pub actor_level: Option<u8>,
  pub object: Option<GameGotoObject>,
}

impl GameGotoReport {
  /// The object where the view can be stood at it, or why not: the registry holds no object by the id, or it is shown on
  /// another level than the actor's, which is the only one the game shows.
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

  /// Where the object is shown, in one line, and what holds it where it is held.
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

  /// A graph level as a line names it.
  fn describe_level(level: Option<u8>) -> String {
    level.map_or_else(|| String::from("no level"), |level| format!("level {level}"))
  }
}
