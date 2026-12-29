use xrf_game_objects::PlacementKey;
use xrf_math::glam::{Mat3, Vec3};

use crate::ladder::ladder_climber::LadderClimber;

/// Ladder of a spawn's climbable object (`CClimableObject`): a box in engine space.
///
/// The longest half-axis is the run, pointing up. The middle one is the width, and the shortest is the normal toward
/// the climbing side. Each keeps its half length, as X-Ray's `m_axis`, `m_side` and `m_norm` do.
#[derive(Clone, Debug, PartialEq)]
pub struct MovementLadder {
  /// Placement of the object it belongs to, which a hold names it by.
  pub placement: PlacementKey,
  /// Centre of the box.
  pub center: Vec3,
  /// Half the run, pointing up.
  pub axis: Vec3,
  /// Half the width.
  pub side: Vec3,
  /// Half the thickness, toward the climbing side.
  pub normal: Vec3,
}

impl MovementLadder {
  /// Least half thickness of a ladder in metres; a thinner box grows to it backwards (`f_min_width`).
  const MIN_HALF_THICKNESS: f32 = 0.2;

  /// Metres below the lower end along the run within which a climber is still held (`down_leader_extension_tolerance`).
  const LOWER_TOLERANCE: f32 = 0.2;

  /// Metres above the upper end along the run within which a climber is still held (`up_leader_extension_tolerance`).
  const UPPER_TOLERANCE: f32 = 0.0;

  /// Largest gap in metres between the foot sphere and the box at which they still touch (`normal_tolerance`).
  const TOUCH_TOLERANCE: f32 = 0.05;

  /// Creates the ladder of the object `placement` at `position` turned by `rotation`, with box half sizes `half_size`
  /// along its axes (`CClimableObject::net_Spawn`).
  ///
  /// The box's own offset is ignored, as in X-Ray.
  pub fn new(placement: PlacementKey, position: Vec3, rotation: Mat3, half_size: Vec3) -> Self {
    let mut axes: [(f32, Vec3); 3] = [
      (half_size.x, rotation.x_axis),
      (half_size.y, rotation.y_axis),
      (half_size.z, rotation.z_axis),
    ];

    axes.sort_by(|left, right| right.0.total_cmp(&left.0));

    let [(run, run_axis), (width, width_axis), (thickness, normal_axis)] = axes;
    // A thin box grows backwards, keeping its front in place.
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
      placement,
      center,
      axis: run_axis * run * flip,
      side: width_axis * width * flip,
      normal: normal_axis * thickness,
    }
  }

  /// Returns the lower end on the climbing side (`LowerPoint`).
  pub fn get_lower_point(&self) -> Vec3 {
    self.center - self.axis + self.normal
  }

  /// Returns the upper end on the climbing side (`UpperPoint`).
  pub fn get_upper_point(&self) -> Vec3 {
    self.center + self.axis + self.normal
  }

  /// Returns the vector from `foot` to the nearest point of the run's line (`DToAxis`).
  pub fn get_way_to_axis(&self, foot: Vec3) -> Vec3 {
    let axis: Vec3 = self.axis.normalize_or_zero();

    self.center + axis * axis.dot(foot - self.center) - foot
  }

  /// Returns the vector from `foot` to the ladder's plane along its normal (`DToPlain`).
  pub fn get_way_to_plane(&self, foot: Vec3) -> Vec3 {
    let normal: Vec3 = self.normal.normalize_or_zero();

    normal * normal.dot(self.get_way_to_axis(foot))
  }

  /// Returns the distance along the run from `foot` up to the upper point, negative above it (`AxDistToUpperP`).
  pub fn get_distance_to_upper(&self, foot: Vec3) -> f32 {
    self.axis.normalize_or_zero().dot(self.get_upper_point() - foot)
  }

  /// Returns the distance along the run from the lower point up to `foot`, negative below it (`AxDistToLowerP`).
  pub fn get_distance_from_lower(&self, foot: Vec3) -> f32 {
    -self.axis.normalize_or_zero().dot(self.get_lower_point() - foot)
  }

  /// Returns whether `foot`, with a foot sphere of `radius`, stands on the climbing side, `tolerance` metres further
  /// out than X-Ray requires (`BeforeLadder`).
  pub fn is_before(&self, foot: Vec3, radius: f32, tolerance: f32) -> bool {
    let thickness: f32 = self.normal.length();

    self.get_way_to_axis(foot).dot(self.normal.normalize_or_zero()) < -(thickness + radius * 0.5 + tolerance)
  }

  /// Returns whether a foot sphere of `radius` at `foot` touches the ladder's front within its width and run
  /// (`InTouch`).
  pub fn is_in_touch(&self, foot: Vec3, radius: f32) -> bool {
    let sideways: f32 = self.side.normalize_or_zero().dot(self.get_way_to_axis(foot)).abs();

    self.get_way_to_plane(foot).length() < radius + self.normal.length() + Self::TOUCH_TOLERANCE
      && sideways < self.side.length()
      && self.get_distance_from_lower(foot) > -Self::LOWER_TOLERANCE
      && self.get_distance_to_upper(foot) + radius > -Self::UPPER_TOLERANCE
  }

  /// Returns `velocity` of `climber` over `seconds` without the part that would push the foot sphere through the box's
  /// front, as X-Ray's ladder shell stops a body.
  ///
  /// Applies only level with the box and across its width; a body behind the ladder passes.
  pub(crate) fn block(&self, climber: &LadderClimber, velocity: Vec3, seconds: f32) -> Vec3 {
    let normal: Vec3 = self.normal.normalize_or_zero();
    let thickness: f32 = self.normal.length();
    let to_axis: Vec3 = self.get_way_to_axis(climber.foot);
    // Gap from the foot sphere's surface to the front, positive before it.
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

  /// Returns whether a standing body of `height` over a foot sphere of `radius` at `foot` overlaps the box, which is
  /// when X-Ray picks the ladder up (`SetElevator`).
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
