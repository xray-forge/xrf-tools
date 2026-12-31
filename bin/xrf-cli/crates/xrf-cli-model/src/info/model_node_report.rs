use serde::Serialize;
use xrf_math::glam::{DAffine3, DQuat, DVec3};

use crate::info::number_text::NumberText;

/// Bone or another node of a glTF model, and how it stands against the bone above, or in the scene without one.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelNodeReport {
  pub(crate) name: String,
  /// Name of the nearest bone above it.
  bone: Option<String>,
  /// Number of bones above a bone, and 0 for another node.
  depth: usize,
  position: [f64; 3],
  /// Degrees that it is turned by, up to 180.
  angle: f64,
  /// Axis that it is turned about.
  axis: [f64; 3],
  /// Scale along its own axes. That of a mirrored one is negative along X.
  scale: [f64; 3],
}

impl ModelNodeReport {
  /// Least part that a component of an axis has to be to tell its direction. One of the three always is.
  const AXIS_SIGN: f64 = 0.1;

  /// Creates the report of the node `name` that stands at `place` against `bone`.
  pub(crate) fn new(name: &str, bone: Option<&str>, depth: usize, place: &DAffine3) -> Self {
    let (scale, turn, position): (DVec3, DQuat, DVec3) = place.to_scale_rotation_translation();
    // One turn is two rotations of opposite signs.
    let turn: DQuat = if turn.w < 0.0 { -turn } else { turn };
    let (axis, angle): (DVec3, f64) = turn.to_axis_angle();

    Self {
      name: String::from(name),
      bone: bone.map(String::from),
      depth,
      position: position.to_array(),
      angle: angle.to_degrees(),
      axis: axis.to_array(),
      scale: scale.to_array(),
    }
  }

  /// Formats a bone as a line, indented by its depth.
  pub(crate) fn format_bone(&self) -> String {
    format!("{}{}: {}", "  ".repeat(self.depth + 1), self.name, self.format_stand())
  }

  /// Formats a node that is no bone as a line, with the bone it is on.
  pub(crate) fn format_other(&self) -> String {
    format!(
      "  {}: {}{}",
      self.name,
      self
        .bone
        .as_ref()
        .map(|it| format!("on bone {it}, "))
        .unwrap_or_default(),
      self.format_stand()
    )
  }

  fn format_stand(&self) -> String {
    let mut text: String = format!("at {}", NumberText::format_place(self.position));
    let angle: String = NumberText::format(self.angle, 1);
    let scale: String = NumberText::format_place(self.scale);

    if angle != "0.0" {
      // Half a turn about an axis is that about the opposite one.
      let is_opposite: bool = angle == "180.0"
        && self
          .axis
          .iter()
          .find(|it| it.abs() >= Self::AXIS_SIGN)
          .is_some_and(|it| *it < 0.0);
      let axis: [String; 3] = self
        .axis
        .map(|it| NumberText::format(if is_opposite { -it } else { it }, 2));

      text += &format!(", turned {angle} degrees about {}", axis.join(" "));
    }

    if scale != "1.000 1.000 1.000" {
      text += &format!(", scaled {scale}");
    }

    text
  }
}
