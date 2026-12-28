use xray_editable_object::{EditableMesh, EditableMeshCorner, EditableMeshCorners, EditableVMapKind};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_geometry::{MeshVertex, MeshVertexBone};
use xrf_math::{Vector2d, Vector3d};

/// Face corner as `CEditableMesh::GenerateSVertices` gives it to the skeleton export.
///
/// It holds the point, the normal (see [`EditableMeshCorners`]), and the last texture coordinate and the bone weights
/// named by its vertex map reference.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SkinCorner {
  pub(crate) position: Vector3d,
  pub(crate) normal: Vector3d,
  pub(crate) texture_coordinate: Vector2d,
  /// Weights strongest first, at most [`Self::INFLUENCE`], summing to one (`st_VertexWB::prepare_weights`).
  pub(crate) weights: Vec<MeshVertexBone>,
}

impl SkinCorner {
  /// Strongest bones kept by a corner, the four of the Actor Editor's export.
  pub(crate) const INFLUENCE: usize = 4;

  /// Reads the corners of each face of `mesh`.
  ///
  /// `bone_of_map` maps the name of a weight map to its bone (`GetBoneIndexByWMap`).
  ///
  /// # Errors
  ///
  /// Returns an error where [`EditableMeshCorners`] refuses the mesh, an entry holds too few values for its map's kind,
  /// a weight map belongs to no bone, or a corner's weights sum to nothing.
  pub(crate) fn of_mesh(mesh: &EditableMesh, bone_of_map: &HashMap<&str, u16>) -> XrfResult<Vec<[Self; 3]>> {
    EditableMeshCorners::of(mesh)?.read_faces(|corner| Self::of_corner(corner, bone_of_map))
  }

  /// Reads the corner with the last UV named by its reference, as the export keeps it, and its weights prepared.
  fn of_corner(corner: EditableMeshCorner<'_>, bone_of_map: &HashMap<&str, u16>) -> XrfResult<Self> {
    let mut texture_coordinate: Vector2d = Vector2d::ZERO;
    let mut weights: Vec<MeshVertexBone> = Vec::with_capacity(corner.entries.len());

    for entry in &corner.entries {
      match (entry.vmap.kind, entry.values) {
        (EditableVMapKind::Uv, [u, v, ..]) => texture_coordinate = Vector2d::new(*u, *v),
        (EditableVMapKind::Weight, [weight, ..]) => weights.push(MeshVertexBone {
          bone: *bone_of_map
            .get(entry.vmap.name.as_str())
            .ok_or_else(|| XrfError::invalid(format!("Weight map '{}' belongs to no bone", entry.vmap.name)))?,
          weight: *weight,
        }),
        _ => {
          return Err(XrfError::invalid(format!(
            "Vertex map '{}' holds {} values an entry, too few for its kind",
            entry.vmap.name, entry.vmap.dimension
          )));
        }
      }
    }

    // The sort is stable, so equal weights keep the order they were named in.
    weights.sort_by(|first, second| second.weight.total_cmp(&first.weight));
    weights.truncate(Self::INFLUENCE);

    let sum: f32 = weights.iter().map(|bone| bone.weight).sum();

    // Dividing by a sum of nothing would write weights that are not numbers.
    if !weights.is_empty() && !(sum.is_finite() && sum > 0.0) {
      return Err(XrfError::invalid(format!(
        "A vertex at {:?} weighs {sum} in all across its bones, so it follows none",
        corner.position
      )));
    }

    for bone in &mut weights {
      bone.weight /= sum;
    }

    Ok(Self {
      position: corner.position,
      normal: corner.normal,
      texture_coordinate,
      weights,
    })
  }

  /// Returns the corner as an export vertex, its bones sorted by index.
  ///
  /// With `is_one_link`, set for a face whose every corner follows one bone, the bone is padded with a weightless copy.
  pub(crate) fn into_vertex(self, is_one_link: bool) -> MeshVertex {
    let mut bones: Vec<MeshVertexBone> = if is_one_link {
      vec![
        MeshVertexBone {
          bone: self.weights[0].bone,
          weight: 1.0,
        },
        MeshVertexBone {
          bone: self.weights[0].bone,
          weight: 0.0,
        },
      ]
    } else {
      self.weights
    };

    bones.sort_by_key(|bone| bone.bone);

    MeshVertex {
      position: self.position,
      normal: self.normal,
      // Initial basis of `SSkelVert`, until the tangent pass.
      tangent: Vector3d::X,
      binormal: Vector3d::Z,
      texture_coordinate: self.texture_coordinate,
      bones,
    }
  }
}
