use xray_editable_object::{EditableVMap, EditableVMapKind, EditableVMapPoint, EditableVMapReference};
use xrf_bytes::FormatWidth;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector2d;

use crate::object::decompile::geometry::welded_mesh::WeldedMesh;
use crate::object::decompile::mesh::mesh_kind::MeshKind;

/// Vertex maps of a mesh under construction, and the references of its corners into them.
///
/// The order is fixed: the point UV map, a weight map per followed bone in bone order, then the polygon UV map. The
/// last exists only where a seam gives some corner a UV other than its point's. A corner refers to its UV and the
/// weight entries of its point, as `CEditableMesh::GenerateSVertices` reads them.
pub(crate) struct VertexMaps {
  /// UV of each point, from the first corner standing on it.
  point_uvs: Vec<Option<Vector2d>>,
  polygon_uvs: Vec<f32>,
  polygon_points: Vec<u32>,
  polygon_faces: Vec<u32>,
  /// Bone of each weight map.
  weight_bones: Vec<u16>,
  weight_points: Vec<Vec<u32>>,
  weight_values: Vec<Vec<f32>>,
  /// Entries of each point in the weight maps of the bones it follows.
  point_weights: Vec<Vec<EditableVMapPoint>>,
  bone_names: Vec<String>,
  uv_map_name: &'static str,
  pub(crate) references: Vec<EditableVMapReference>,
  /// Reference made for each UV entry and point.
  reference_of: HashMap<[u32; 3], u32>,
}

impl VertexMaps {
  const POINT_UV_MAP: u32 = 0;
  const FIRST_WEIGHT_MAP: u32 = 1;

  /// Creates the maps of the points of `welded`, named as the SDK names those of a mesh of `kind`.
  ///
  /// # Errors
  ///
  /// Returns an error when a point's bone is past those `kind` names, or a count outgrows a `u32`.
  pub(crate) fn new(welded: &WeldedMesh, kind: MeshKind<'_>) -> XrfResult<Self> {
    let bone_names: &[String] = kind.get_bone_names();
    let mut weight_bones: Vec<u16> = welded
      .point_influences
      .iter()
      .flat_map(|influences| influences.iter().map(|(bone, _)| bone))
      .collect();

    weight_bones.sort_unstable();
    weight_bones.dedup();

    if let Some(bone) = weight_bones.iter().find(|bone| usize::from(**bone) >= bone_names.len()) {
      return Err(XrfError::invalid(format!(
        "A vertex is linked to bone {bone}, past the OGF's {} bones",
        bone_names.len()
      )));
    }

    let mut weight_points: Vec<Vec<u32>> = vec![Vec::new(); weight_bones.len()];
    let mut weight_values: Vec<Vec<f32>> = vec![Vec::new(); weight_bones.len()];
    let mut point_weights: Vec<Vec<EditableVMapPoint>> = Vec::with_capacity(welded.point_influences.len());

    for (point, influences) in welded.point_influences.iter().enumerate() {
      let mut entries: Vec<EditableVMapPoint> = Vec::new();

      for (bone, weight) in influences.iter() {
        let map: usize = weight_bones
          .binary_search(&bone)
          .expect("every bone a point follows has a weight map");

        entries.push(EditableVMapPoint {
          vmap: Self::FIRST_WEIGHT_MAP + u32::narrow(map, "Decompiled mesh weight maps")?,
          index: u32::narrow(weight_points[map].len(), "Decompiled mesh weights")?,
        });
        weight_points[map].push(u32::narrow(point, "Decompiled mesh points")?);
        weight_values[map].push(weight);
      }

      point_weights.push(entries);
    }

    Ok(Self {
      point_uvs: vec![None; welded.points.len()],
      polygon_uvs: Vec::new(),
      polygon_points: Vec::new(),
      polygon_faces: Vec::new(),
      weight_bones,
      weight_points,
      weight_values,
      point_weights,
      bone_names: bone_names.to_vec(),
      uv_map_name: kind.get_uv_map_name(),
      references: Vec::new(),
      reference_of: HashMap::new(),
    })
  }

  /// Returns the reference of a corner on `point` of `face` with `uv`, shared by corners that refer alike.
  ///
  /// # Errors
  ///
  /// Returns an error when a count outgrows a `u32`.
  pub(crate) fn refer(&mut self, point: u32, face: u32, uv: Vector2d) -> XrfResult<u32> {
    let point_index: usize = usize::try_from(point).expect("a point index fits the platform");
    let uv_entry: EditableVMapPoint = match self.point_uvs[point_index] {
      None => {
        self.point_uvs[point_index] = Some(uv);

        EditableVMapPoint {
          vmap: Self::POINT_UV_MAP,
          index: point,
        }
      }
      Some(point_uv) if point_uv.to_array().map(f32::to_bits) == uv.to_array().map(f32::to_bits) => EditableVMapPoint {
        vmap: Self::POINT_UV_MAP,
        index: point,
      },
      Some(_) => {
        let index: u32 = u32::narrow(self.polygon_points.len(), "Decompiled mesh polygon UVs")?;

        self.polygon_uvs.extend(uv.to_array());
        self.polygon_points.push(point);
        self.polygon_faces.push(face);

        EditableVMapPoint {
          vmap: self.get_polygon_map()?,
          index,
        }
      }
    };
    // The weight entries depend on the point alone, so the UV entry and the point decide the reference.
    let key: [u32; 3] = [uv_entry.vmap, uv_entry.index, point];

    if let Some(reference) = self.reference_of.get(&key) {
      return Ok(*reference);
    }

    let reference: u32 = u32::narrow(self.references.len(), "Decompiled mesh vertex map references")?;
    let mut entries: Vec<EditableVMapPoint> = Vec::with_capacity(1 + self.point_weights[point_index].len());

    entries.push(uv_entry);
    entries.extend_from_slice(&self.point_weights[point_index]);

    self.references.push(EditableVMapReference { points: entries });
    self.reference_of.insert(key, reference);

    Ok(reference)
  }

  /// Returns the maps, in their fixed order.
  pub(crate) fn into_vmaps(self) -> Vec<EditableVMap> {
    let mut vmaps: Vec<EditableVMap> = vec![EditableVMap {
      name: String::from(self.uv_map_name),
      dimension: 2,
      kind: EditableVMapKind::Uv,
      values: self
        .point_uvs
        .iter()
        .flat_map(|uv| uv.unwrap_or(Vector2d::ZERO).to_array())
        .collect(),
      vertex_indices: (0..).take(self.point_uvs.len()).collect(),
      polygon_indices: None,
    }];

    for ((bone, points), values) in self.weight_bones.iter().zip(self.weight_points).zip(self.weight_values) {
      vmaps.push(EditableVMap {
        name: self.bone_names[usize::from(*bone)].clone(),
        dimension: 1,
        kind: EditableVMapKind::Weight,
        values,
        vertex_indices: points,
        polygon_indices: None,
      });
    }

    if !self.polygon_points.is_empty() {
      vmaps.push(EditableVMap {
        name: String::from(self.uv_map_name),
        dimension: 2,
        kind: EditableVMapKind::Uv,
        values: self.polygon_uvs,
        vertex_indices: self.polygon_points,
        polygon_indices: Some(self.polygon_faces),
      });
    }

    vmaps
  }

  /// Returns the index of the polygon UV map, after every weight map.
  fn get_polygon_map(&self) -> XrfResult<u32> {
    Ok(Self::FIRST_WEIGHT_MAP + u32::narrow(self.weight_bones.len(), "Decompiled mesh weight maps")?)
  }
}
