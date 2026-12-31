use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use oxijolt::{CompoundChild, Shape};
use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Mat3, Quat, Vec3};
use xrf_math::{Aabb, Vector3d};

use crate::jolt::jolt_vectors::JoltVectors;
use crate::obstacle::obstacle_part::ObstaclePart;
use crate::obstacle::obstacle_place::ObstaclePlace;

/// Solid form of an obstacle, its parts joined into one engine shape that every obstacle of the form shares. It belongs
/// to no world, so it can be cached with other data read from game files.
#[derive(Clone)]
pub struct ObstacleShape {
  shape: Arc<Shape>,
  parts: usize,
  /// Bound on the distance from the origin of its own space to any point, in metres.
  reach: f32,
}

impl ObstacleShape {
  /// Edge rounding of a box or cylinder in metres, Jolt's default. A thinner part gets a smaller one.
  const CONVEX_RADIUS: f32 = 0.05;

  /// Joins `parts` into one form.
  ///
  /// # Errors
  ///
  /// Returns an error for no parts, or a part the engine refuses: a size not positive or out of its range, or a
  /// rotation that is not unit.
  pub fn new(parts: &[ObstaclePart]) -> XrfResult<Self> {
    if parts.is_empty() {
      return Err(XrfError::invalid("An obstacle needs at least one solid part"));
    }

    let shapes: Vec<PartShape> = parts.iter().map(Self::create_part).collect::<XrfResult<_>>()?;
    let children: Vec<CompoundChild<'_>> = shapes
      .iter()
      .map(|part| CompoundChild {
        shape: &part.shape,
        position: JoltVectors::create_vector(part.center),
        rotation: JoltVectors::create_rotation(part.rotation),
        // Not a game material, so a character standing on it reports none.
        user_data: u32::MAX,
      })
      .collect();
    let shape: Shape = Shape::new_compound(&children).map_err(Self::create_error)?;

    let (min, max) = shape.local_bounds();
    let corner: Vec3 = JoltVectors::read_vector(min)
      .abs()
      .max(JoltVectors::read_vector(max).abs());
    // The engine gives a compound's bounds relative to its centre of mass.
    let reach: f32 = JoltVectors::read_vector(shape.center_of_mass()).length() + corner.length();

    Ok(Self {
      reach,
      shape: Arc::new(shape),
      parts: parts.len(),
    })
  }

  /// Returns the number of parts in the form.
  pub fn get_parts(&self) -> usize {
    self.parts
  }

  /// Returns a bound on the distance from the origin of its own space to any point of the form, in metres.
  pub fn get_reach(&self) -> f32 {
    self.reach
  }

  /// Returns the box around the form in its own space, as its centre and half its size.
  pub fn get_box(&self) -> (Vec3, Vec3) {
    let (min, max) = self.shape.local_bounds();
    let (min, max): (Vec3, Vec3) = (JoltVectors::read_vector(min), JoltVectors::read_vector(max));

    // The engine gives a compound's bounds relative to its centre of mass.
    (
      JoltVectors::read_vector(self.shape.center_of_mass()) + (min + max) * 0.5,
      (max - min) * 0.5,
    )
  }

  /// Returns the box around the form at `place`, along the axes of the world: no smaller than the form, and larger for
  /// one that is turned.
  pub fn find_bounds(&self, place: ObstaclePlace) -> Aabb {
    let (center, half): (Vec3, Vec3) = self.get_box();
    let center: Vec3 = place.position + place.rotation * center;
    let axes: Mat3 = Mat3::from_quat(place.rotation);
    let reach: Vec3 = axes.x_axis.abs() * half.x + axes.y_axis.abs() * half.y + axes.z_axis.abs() * half.z;

    Aabb {
      min: Vector3d::from(center - reach),
      max: Vector3d::from(center + reach),
    }
  }

  pub(crate) fn get_shape(&self) -> &Shape {
    &self.shape
  }

  /// Creates the engine shape of `part` about its own centre, with its placement in the form.
  fn create_part(part: &ObstaclePart) -> XrfResult<PartShape> {
    let created = match *part {
      ObstaclePart::Box {
        center,
        rotation,
        half_extents,
      } => Shape::new_box_with_convex_radius(
        JoltVectors::create_vector(half_extents),
        Self::CONVEX_RADIUS.min(half_extents.min_element()),
      )
      .map(|shape| PartShape::new(shape, center, rotation)),
      ObstaclePart::Sphere { center, radius } => {
        Shape::new_sphere(radius).map(|shape| PartShape::new(shape, center, Quat::IDENTITY))
      }
      ObstaclePart::Cylinder {
        center,
        rotation,
        half_height,
        radius,
      } => {
        Shape::new_cylinder_with_convex_radius(half_height, radius, Self::CONVEX_RADIUS.min(half_height.min(radius)))
          .map(|shape| PartShape::new(shape, center, rotation))
      }
      ObstaclePart::Capsule {
        center,
        rotation,
        half_height,
        radius,
      } => Shape::new_capsule(half_height, radius).map(|shape| PartShape::new(shape, center, rotation)),
    };

    created.map_err(|error| XrfError::invalid(format!("An obstacle part does not build ({part:?}): {error}")))
  }

  fn create_error(error: impl fmt::Display) -> XrfError {
    XrfError::internal(format!("physics: {error}"))
  }
}

/// Engine shape of one part about its own centre, with its placement in the form.
struct PartShape {
  shape: Shape,
  center: Vec3,
  rotation: Quat,
}

impl PartShape {
  fn new(shape: Shape, center: Vec3, rotation: Quat) -> Self {
    Self {
      shape,
      center,
      rotation,
    }
  }
}

impl Serialize for ObstacleShape {
  /// Writes the number of parts, the reach, the centre of mass and the bounds; the parts themselves are not written.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let (min, max) = self.shape.local_bounds();
    let mut fields: S::SerializeStruct = serializer.serialize_struct("ObstacleShape", 5)?;

    fields.serialize_field("parts", &self.parts)?;
    fields.serialize_field("reach", &self.reach)?;
    fields.serialize_field("center_of_mass", &JoltVectors::read_vector(self.shape.center_of_mass()))?;
    fields.serialize_field("min", &JoltVectors::read_vector(min))?;
    fields.serialize_field("max", &JoltVectors::read_vector(max))?;
    fields.end()
  }
}

impl Debug for ObstacleShape {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ObstacleShape")
      .field("parts", &self.parts)
      .finish_non_exhaustive()
  }
}
