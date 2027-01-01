use serde::Serialize;
use xrf_game_collision::RigidBody;

/// Fall of an inspected loose item.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectRigidBody {
  /// Velocity in engine space.
  pub(crate) velocity_m_per_s: [f32; 3],
  /// Spin about the axes of engine space.
  pub(crate) spin_rad_per_s: [f32; 3],
  /// Seconds it has hardly moved; it rests once this is long enough.
  pub(crate) calm_s: f32,
}

impl GameInspectRigidBody {
  /// Creates the description of `body`.
  pub(crate) fn of(body: &RigidBody) -> Self {
    Self {
      velocity_m_per_s: body.velocity.to_array(),
      spin_rad_per_s: body.spin.to_array(),
      calm_s: body.calm,
    }
  }

  /// Describes how fast it falls and turns, and whether it is about to rest.
  pub(crate) fn describe(&self) -> Vec<String> {
    let get_length = |[x, y, z]: [f32; 3]| (x * x + y * y + z * z).sqrt();
    let mut lines: Vec<String> = vec![format!(
      "falling at {:.1} m/s, turning at {:.1} rad/s",
      get_length(self.velocity_m_per_s),
      get_length(self.spin_rad_per_s)
    )];

    if self.calm_s > 0.0 {
      lines.push(format!("still for {:.1} s", self.calm_s));
    }

    lines
  }
}
