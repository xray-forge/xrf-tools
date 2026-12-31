use xrf_math::{Aabb, Vector3d};
use xrf_mesh::Mesh;
use xrf_skeleton::Skeleton;
use xrf_visual::{VisualDependencies, VisualPackage, VisualPacker};

/// Box that is drawn for an authored model that is refused, so that its author sees where the fault is.
pub(crate) struct PlaceholderVisual;

impl PlaceholderVisual {
  /// Half the length of a side, in metres.
  const HALF_SIDE: f32 = 0.25;
  const SHADER: &'static str = "models.model";
  /// Corners of a side, anticlockwise from outside in a right-handed space.
  const CORNERS: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

  /// Packs the box, with the picture of a missing texture on every side.
  pub(crate) fn pack() -> VisualPackage {
    VisualPacker::pack_model(vec![Self::create_mesh()], &Skeleton::default())
  }

  /// Returns the bounds of the box, which stands on the model's origin.
  pub(crate) fn get_bounds() -> Aabb {
    Aabb {
      min: Vector3d::new(-Self::HALF_SIDE, 0.0, -Self::HALF_SIDE),
      max: Vector3d::new(Self::HALF_SIDE, Self::HALF_SIDE * 2.0, Self::HALF_SIDE),
    }
  }

  fn create_mesh() -> Mesh {
    let mut mesh: Mesh = Mesh {
      material: Some(format!(
        "{}\\{}",
        VisualDependencies::MISSING_TEXTURE_REFERENCE,
        Self::SHADER
      )),
      ..Mesh::default()
    };

    for axis in 0..3 {
      for side in [-1.0, 1.0] {
        let first: u32 = mesh.positions.len() as u32;
        let mut normal: [f32; 3] = [0.0; 3];

        normal[axis] = side;

        for [across, along] in Self::CORNERS {
          let mut position: [f32; 3] = [0.0; 3];

          position[axis] = side * Self::HALF_SIDE;
          position[(axis + 1) % 3] = across * side * Self::HALF_SIDE;
          position[(axis + 2) % 3] = along * Self::HALF_SIDE;
          position[1] += Self::HALF_SIDE;
          mesh.positions.push(position);
          mesh.normals.push(normal);
          mesh.uvs.push([0.5 + across / 2.0, 0.5 - along / 2.0]);
        }

        mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
      }
    }

    mesh
  }
}
