use xray_spawn::{AlifeObjectInherited, Shape};
use xrf_game_definition::DefinitionWriter;
use xrf_math::Affine3d;
use xrf_math::glam::{Mat3, Vec3};

use crate::import::config_vector::ConfigVector;
use crate::import::definition_import_note::DefinitionImportNote;

/// Import of the shapes of a placed object into its volume.
pub(crate) struct VolumeImport;

impl VolumeImport {
  /// Most that a corner of an imported box may be off before it is noted, in metres.
  const TOLERANCE: f32 = 0.01;

  /// Writes the volume of the object that `inherited` tells of to `placement`, of the header `header`: a restrictor or
  /// a kind built on it. A shape without an inside is noted and left out, and so is what a skewed box loses.
  pub(crate) fn write(
    placement: &mut DefinitionWriter,
    header: &str,
    inherited: &AlifeObjectInherited,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    let mut number: usize = 0;

    for shape in Self::get_shapes(inherited) {
      let path: String = format!("volume.shapes.{}", number + 1);

      let is_written: bool = match shape {
        Shape::Sphere(sphere) if sphere.radius > 0.0 => {
          placement.write(&format!("{path}.center"), ConfigVector::of(Vec3::from(&sphere.center)));
          placement.write(&format!("{path}.radius"), sphere.radius);

          true
        }
        Shape::Sphere(_) => false,
        Shape::Box(sides) => Self::write_box(placement, header, &path, sides, notes),
      };

      if is_written {
        number += 1;
      } else {
        notes.push(DefinitionImportNote::of_key(
          header,
          "volume",
          "loses a shape that has no inside",
        ));
      }
    }
  }

  /// Returns the shapes that make the volume of the object. A ladder and a smart cover have shapes too, but those are
  /// no space to be in.
  pub(crate) fn get_shapes(inherited: &AlifeObjectInherited) -> &[Shape] {
    match inherited {
      AlifeObjectInherited::CseAlifeObjectClimable(_) | AlifeObjectInherited::SeSmartCover(_) => &[],
      _ => inherited.get_shapes().unwrap_or_default(),
    }
  }

  /// Writes the box whose sides are the axes of `sides` at `path`, as a size and a turn; `false` for a flat one.
  fn write_box(
    placement: &mut DefinitionWriter,
    header: &str,
    path: &str,
    sides: &Affine3d,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> bool {
    let mut axes: Mat3 = Mat3::from_cols(
      Vec3::from(&sides.x_axis),
      Vec3::from(&sides.y_axis),
      Vec3::from(&sides.z_axis),
    );
    let size: Vec3 = Vec3::new(axes.x_axis.length(), axes.y_axis.length(), axes.z_axis.length());

    if size.min_element() <= 0.0 {
      return false;
    }

    // A mirrored box is the same box, and a turn cannot mirror.
    if axes.determinant() < 0.0 {
      axes.z_axis = -axes.z_axis;
    }

    let turn: Affine3d = Affine3d {
      x_axis: (axes.x_axis / size.x).into(),
      y_axis: (axes.y_axis / size.y).into(),
      z_axis: (axes.z_axis / size.z).into(),
      ..Affine3d::IDENTITY
    };
    let angles: Vec3 = Vec3::from(&turn.get_xyz());

    placement.write(
      &format!("{path}.center"),
      ConfigVector::of(Vec3::from(&sides.translation)),
    );
    placement.write(&format!("{path}.size"), ConfigVector::of(size));
    placement.write(
      &format!("{path}.rotation"),
      ConfigVector::of(angles.map(f32::to_degrees)),
    );

    let off: f32 = Self::measure(&axes, size, &Affine3d::from_xyz(&angles.into()));

    if off > Self::TOLERANCE {
      notes.push(DefinitionImportNote::of_key(
        header,
        path,
        format!("is skewed in the spawn, and a box is not, so a corner of it moves by {off:.2} metres"),
      ));
    }

    true
  }

  /// Returns how far a corner of the box of `size` turned by `turn` is from that of the box of `axes`, at most.
  fn measure(axes: &Mat3, size: Vec3, turn: &Affine3d) -> f32 {
    let written: Mat3 = Mat3::from_cols(
      Vec3::from(&turn.x_axis) * size.x,
      Vec3::from(&turn.y_axis) * size.y,
      Vec3::from(&turn.z_axis) * size.z,
    );
    let off: Mat3 = written - *axes;

    // Opposite corners are off by the same, so four of the eight tell.
    [
      Vec3::new(0.5, 0.5, 0.5),
      Vec3::new(-0.5, 0.5, 0.5),
      Vec3::new(0.5, -0.5, 0.5),
      Vec3::new(0.5, 0.5, -0.5),
    ]
    .into_iter()
    .map(|corner| (off * corner).length())
    .fold(0.0, f32::max)
  }
}
