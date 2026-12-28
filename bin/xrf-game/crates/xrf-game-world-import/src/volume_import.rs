use xray_spawn::{AlifeObjectInherited, Shape};
use xrf_collections::HashMap;
use xrf_game_objects::{PlacementKey, Placements};
use xrf_game_volumes::{VolumePart, VolumePartShape};
use xrf_math::Vector3d;
use xrf_math::glam::{Mat3, Vec3};

/// Reader of the shapes in spawn packets into the volume parts of their placements.
pub(crate) struct VolumeImport;

impl VolumeImport {
  /// Creates the part of each of `placements` whose object has a volume: a restrictor and the kinds built on it.
  ///
  /// A ladder and a smart cover have shapes too, but those are no space to be in.
  pub(crate) fn create_parts(placements: &Placements) -> HashMap<PlacementKey, VolumePart> {
    placements
      .iter()
      .filter(|placement| {
        !matches!(
          placement.object.inherited,
          AlifeObjectInherited::CseAlifeObjectClimable(_) | AlifeObjectInherited::SeSmartCover(_)
        )
      })
      .filter_map(|placement| {
        let shapes: Vec<VolumePartShape> = placement
          .object
          .inherited
          .get_shapes()?
          .iter()
          .map(Self::create_shape)
          .collect();

        (!shapes.is_empty()).then(|| (placement.key.clone(), VolumePart { shapes }))
      })
      .collect()
  }

  fn create_shape(shape: &Shape) -> VolumePartShape {
    let convert = |vector: &Vector3d| Vec3::new(vector.x, vector.y, vector.z);

    match shape {
      Shape::Sphere(sphere) => VolumePartShape::Sphere {
        center: convert(&sphere.center),
        radius: sphere.radius,
      },
      Shape::Box(sides) => VolumePartShape::Box {
        center: convert(&sides.translation),
        sides: Mat3::from_cols(convert(&sides.x_axis), convert(&sides.y_axis), convert(&sides.z_axis)),
      },
    }
  }
}
