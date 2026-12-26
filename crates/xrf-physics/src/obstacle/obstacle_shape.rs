use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use oxijolt::{CompoundChild, Shape};
use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Quat, Vec3};

use crate::jolt::jolt_vectors::JoltVectors;
use crate::obstacle::obstacle_part::ObstaclePart;

/// The solid form of an obstacle, its parts joined once into one engine shape that every obstacle of the form shares,
/// as every object wearing one visual shares its shell's form. Built apart from any world, so it can be kept with a
/// game's other data read from its files.
#[derive(Clone)]
pub struct ObstacleShape {
  shape: Arc<Shape>,
  parts: usize,
  /// How far from its own space's origin it reaches, in metres.
  reach: f32,
}

impl ObstacleShape {
  /// Most rounding of a box's or cylinder's edges, Jolt's default, narrowed for a part thinner than it.
  const CONVEX_RADIUS: f32 = 0.05;

  /// Joins `parts` into one form.
  ///
  /// # Errors
  ///
  /// Returns an error for no parts, or a part the engine refuses: a size not positive or past its range, a rotation
  /// not unit.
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
        // No game material: a character standing on it names none.
        user_data: u32::MAX,
      })
      .collect();
    let shape: Shape = Shape::new_compound(&children).map_err(Self::create_error)?;

    let (min, max) = shape.local_bounds();
    let corner: Vec3 = JoltVectors::read_vector(min)
      .abs()
      .max(JoltVectors::read_vector(max).abs());
    // The engine tells a compound's bounds about its centre of mass.
    let reach: f32 = JoltVectors::read_vector(shape.center_of_mass()).length() + corner.length();

    Ok(Self {
      reach,
      shape: Arc::new(shape),
      parts: parts.len(),
    })
  }

  /// How many parts the form joins.
  pub fn get_parts(&self) -> usize {
    self.parts
  }

  /// How far from its own space's origin it reaches at most, in metres.
  pub fn get_reach(&self) -> f32 {
    self.reach
  }

  pub(crate) fn get_shape(&self) -> &Shape {
    &self.shape
  }

  /// The engine shape of `part` about its own centre, with where it stands in the form.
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

/// One part's engine shape about its own centre, with where it stands in the form.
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
  /// Writes the form by its extents, which is an outline of it: the engine keeps its parts.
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
