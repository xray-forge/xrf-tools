use xrf_math::glam::{Mat3, Vec3};

use crate::ladder::ladder_climber::LadderClimber;

/// Ladder from a spawn's climbable object (`CClimableObject`), in engine space: a box whose longest half-axis is its
/// run, pointing up, its middle one its width and its shortest one its normal, towards the side it is climbed from.
/// Each is kept at its half length, as X-Ray keeps `m_axis`, `m_side` and `m_norm`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementLadder {
  /// Centre of the box.
  pub center: Vec3,
  /// Half the run, pointing up.
  pub axis: Vec3,
  /// Half the width.
  pub side: Vec3,
  /// Half the thickness, towards the climbing side.
  pub normal: Vec3,
}

impl MovementLadder {
  /// Thinnest half thickness X-Ray gives a ladder; a thinner box grows to it backwards (`f_min_width`).
  const MIN_HALF_THICKNESS: f32 = 0.2;

  /// Below its lower end, the distance along its run it still holds a climber (`down_leader_extension_tolerance`).
  const LOWER_TOLERANCE: f32 = 0.2;

  /// Above its upper end, the same (`up_leader_extension_tolerance`).
  const UPPER_TOLERANCE: f32 = 0.0;

  /// Beyond its normal's half thickness and the foot radius, the gap still touching it (`normal_tolerance`).
  const TOUCH_TOLERANCE: f32 = 0.05;

  /// Creates the ladder of an object at `position` turned by `rotation`, with box half sizes `half_size` along its own
  /// axes, as `CClimableObject::net_Spawn` sorts them; the box's own offset is ignored, as X-Ray ignores it.
  pub fn new(position: Vec3, rotation: Mat3, half_size: Vec3) -> Self {
    let mut axes: [(f32, Vec3); 3] = [
      (half_size.x, rotation.x_axis),
      (half_size.y, rotation.y_axis),
      (half_size.z, rotation.z_axis),
    ];

    axes.sort_by(|left, right| right.0.total_cmp(&left.0));

    let [(run, run_axis), (width, width_axis), (thickness, normal_axis)] = axes;
    // A thin box grows backwards, keeping its front where the level put it.
    let (thickness, center): (f32, Vec3) = if thickness < Self::MIN_HALF_THICKNESS {
      (
        Self::MIN_HALF_THICKNESS,
        position - normal_axis * Self::MIN_HALF_THICKNESS,
      )
    } else {
      (thickness, position)
    };
    let flip: f32 = if run_axis.y < 0.0 { -1.0 } else { 1.0 };

    Self {
      center,
      axis: run_axis * run * flip,
      side: width_axis * width * flip,
      normal: normal_axis * thickness,
    }
  }

  /// Returns the point the lower end is climbed on from, on the climbing side (`LowerPoint`).
  pub fn get_lower_point(&self) -> Vec3 {
    self.center - self.axis + self.normal
  }

  /// Returns the point the upper end is climbed off at, on the climbing side (`UpperPoint`).
  pub fn get_upper_point(&self) -> Vec3 {
    self.center + self.axis + self.normal
  }

  /// Returns the way from `foot` to the nearest point of the run's line (`DToAxis`).
  pub fn get_way_to_axis(&self, foot: Vec3) -> Vec3 {
    let axis: Vec3 = self.axis.normalize_or_zero();

    self.center + axis * axis.dot(foot - self.center) - foot
  }

  /// Returns the way from `foot` to the ladder's plane along its normal (`DToPlain`).
  pub fn get_way_to_plane(&self, foot: Vec3) -> Vec3 {
    let normal: Vec3 = self.normal.normalize_or_zero();

    normal * normal.dot(self.get_way_to_axis(foot))
  }

  /// Returns the distance from `foot` to the upper point along the run, above it negative (`AxDistToUpperP`).
  pub fn get_distance_to_upper(&self, foot: Vec3) -> f32 {
    self.axis.normalize_or_zero().dot(self.get_upper_point() - foot)
  }

  /// Returns the distance from the lower point up to `foot` along the run, below it negative (`AxDistToLowerP`).
  pub fn get_distance_from_lower(&self, foot: Vec3) -> f32 {
    -self.axis.normalize_or_zero().dot(self.get_lower_point() - foot)
  }

  /// Returns whether `foot`, of a foot sphere of `radius`, stands on the climbing side, `tolerance` metres further
  /// than X-Ray asks (`BeforeLadder`).
  pub fn is_before(&self, foot: Vec3, radius: f32, tolerance: f32) -> bool {
    let thickness: f32 = self.normal.length();

    self.get_way_to_axis(foot).dot(self.normal.normalize_or_zero()) < -(thickness + radius * 0.5 + tolerance)
  }

  /// Returns whether a foot sphere at `foot` of `radius` touches the ladder's front within its width and run
  /// (`InTouch`).
  pub fn is_in_touch(&self, foot: Vec3, radius: f32) -> bool {
    let sideways: f32 = self.side.normalize_or_zero().dot(self.get_way_to_axis(foot)).abs();

    self.get_way_to_plane(foot).length() < radius + self.normal.length() + Self::TOUCH_TOLERANCE
      && sideways < self.side.length()
      && self.get_distance_from_lower(foot) > -Self::LOWER_TOLERANCE
      && self.get_distance_to_upper(foot) + radius > -Self::UPPER_TOLERANCE
  }

  /// Returns `velocity` of `climber` over `seconds` kept out of the box's front, as X-Ray's ladder shell stops a body:
  /// level with the box and across its width, the part of a push that would take the foot sphere through the front is
  /// dropped. A body behind the ladder passes.
  pub(crate) fn block(&self, climber: &LadderClimber, velocity: Vec3, seconds: f32) -> Vec3 {
    let normal: Vec3 = self.normal.normalize_or_zero();
    let thickness: f32 = self.normal.length();
    let to_axis: Vec3 = self.get_way_to_axis(climber.foot);
    // From the foot sphere's surface to the front, positive before it.
    let gap: f32 = -to_axis.dot(normal) - thickness - climber.radius;
    let inwards: f32 = -velocity.dot(normal);
    let is_across: bool = self.side.normalize_or_zero().dot(to_axis).abs() < self.side.length() + climber.radius;
    let is_level: bool = self.axis.normalize_or_zero().dot(climber.foot - self.center).abs() <= self.axis.length();
    let is_behind: bool = gap < -2.0 * (thickness + climber.radius);
    let allowed: f32 = gap.max(0.0) / seconds;

    if inwards <= allowed || !is_across || !is_level || is_behind {
      return velocity;
    }

    velocity + normal * (inwards - allowed)
  }

  /// Returns whether a standing body of `height` over a foot sphere at `foot` of `radius` overlaps the box, as a
  /// contact with X-Ray's ladder shell picks the ladder up (`SetElevator`).
  pub fn is_touched(&self, foot: Vec3, radius: f32, height: f32) -> bool {
    let offset: Vec3 = foot - self.center;
    let along: f32 = self.axis.normalize_or_zero().dot(offset);
    let across: f32 = self.side.normalize_or_zero().dot(offset).abs();
    let through: f32 = self.normal.normalize_or_zero().dot(offset).abs();
    let run: f32 = self.axis.length();

    across <= self.side.length() + radius
      && through <= self.normal.length() + radius
      && along <= run + radius
      && along >= -run - height
  }
}
