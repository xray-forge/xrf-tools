use std::cell::LazyCell;

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfBuilder;
use xrf_gltf::json::mesh::{Mode, Primitive, Semantic};
use xrf_gltf::json::validation::Checked;
use xrf_gltf::json::{Accessor, Index, Material};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_visual::{VisualDrawRange, VisualMesh};

use crate::mesh::model_vertex::ModelVertex;

/// Vertices and triangles of one part of a model, as glTF holds them.
pub(crate) struct ModelGeometry {
  /// Vertices the triangles use, in the order they use them, with no two equal.
  pub(crate) vertices: Vec<ModelVertex>,
  /// Whether bones move the part.
  is_skinned: bool,
  /// Triangles of the finest detail level.
  pub(crate) indices: Vec<u16>,
  /// Vertices of the source that had no normal, or texture coordinates that are not numbers.
  pub(crate) repaired: usize,
}

impl ModelGeometry {
  /// Normal of a vertex when neither it nor its triangles have a direction.
  const UP: [f32; 3] = [0.0, 1.0, 0.0];

  /// Reads the `drawn` range of one part's mesh.
  ///
  /// X-Ray also splits a vertex where its tangents differ. Those are not kept, so equal vertices become one. Texture
  /// coordinates that are not numbers become zero, and a vertex without a normal takes that of its triangles.
  ///
  /// # Errors
  ///
  /// Returns an error when glTF cannot hold a vertex, or the part has more of them than its indices can name.
  pub(crate) fn read(drawn: VisualDrawRange, mesh: &VisualMesh) -> XrfResult<Self> {
    let sources: &[u32] = &mesh.indices[drawn.start as usize..(drawn.start + drawn.count) as usize];
    let mut indices: Vec<u16> = Vec::with_capacity(sources.len());
    let mut vertices: Vec<ModelVertex> = Vec::new();
    let mut repaired: usize = 0;
    // Place of each source vertex once a triangle has used it, and of each distinct one.
    let mut placed: Vec<Option<u16>> = vec![None; mesh.positions.len()];
    let mut distinct: HashMap<[u32; 14], u16> = HashMap::default();
    let face_normals: LazyCell<Vec<[f32; 3]>, _> = LazyCell::new(|| Self::sum_face_normals(sources, &mesh.positions));

    for source in sources {
      let source: usize = *source as usize;

      if let Some(place) = placed[source] {
        indices.push(place);

        continue;
      }

      // Shipped models have a few that are not numbers, which smear the texture over a triangle or two.
      let coordinates: Option<[f32; 2]> = Some(mesh.uvs[source]).filter(|it| it.iter().all(|it| it.is_finite()));
      // Others have a few of zero length, nearly all at triangles without an area.
      let normal: Option<[f32; 3]> = Self::normalize(mesh.normals[source]);

      repaired += usize::from(coordinates.is_none() || normal.is_none());

      let mut vertex: ModelVertex = ModelVertex::new(
        mesh.positions[source],
        normal
          .or_else(|| Self::normalize(face_normals[source]))
          .unwrap_or(Self::UP),
        coordinates.unwrap_or_default(),
      )?;

      if let Some(skin) = &mesh.skin {
        vertex = vertex.with_links(skin.bones[source], skin.weights[source])?;
      }

      let next: usize = vertices.len();
      let place: u16 = *distinct.entry(vertex.to_bits()).or_insert_with(|| {
        vertices.push(vertex);

        next as u16
      });

      // The format keeps the largest index for itself.
      if vertices.len() > usize::from(u16::MAX) {
        return Err(XrfError::invalid(format!("it has more than {} vertices", u16::MAX)));
      }

      placed[source] = Some(place);
      indices.push(place);
    }

    Ok(Self {
      vertices,
      is_skinned: mesh.skin.is_some(),
      indices,
      repaired,
    })
  }

  /// Stores the part in a document, and returns the primitive that draws it with `material`.
  pub(crate) fn push_into(&self, builder: &mut GltfBuilder, material: Index<Material>) -> Primitive {
    let mut attributes: Vec<(Semantic, Index<Accessor>)> = vec![
      (
        Semantic::Positions,
        builder.push_positions(&self.collect(|it| it.position)),
      ),
      (Semantic::Normals, builder.push_normals(&self.collect(|it| it.normal))),
      (
        Semantic::TexCoords(0),
        builder.push_texture_coordinates(&self.collect(|it| it.texture_coordinates)),
      ),
    ];

    if self.is_skinned {
      attributes.push((Semantic::Joints(0), builder.push_joints(&self.collect(|it| it.joints))));
      attributes.push((
        Semantic::Weights(0),
        builder.push_weights(&self.collect(|it| it.weights)),
      ));
    }

    Primitive {
      attributes: attributes
        .into_iter()
        .map(|(semantic, accessor)| (Checked::Valid(semantic), accessor))
        .collect(),
      extensions: None,
      extras: Default::default(),
      indices: Some(builder.push_indices(&self.indices)),
      material: Some(material),
      mode: Checked::Valid(Mode::Triangles),
      targets: None,
    }
  }

  /// Returns the normals of the triangles around each vertex added up, the larger triangles weighing more.
  fn sum_face_normals(indices: &[u32], positions: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let mut sums: Vec<Vec3> = vec![Vec3::ZERO; positions.len()];

    for triangle in indices.as_chunks::<3>().0 {
      let [a, b, c] = triangle.map(|it| Vec3::from(positions[it as usize]));
      let normal: Vec3 = (b - a).cross(c - a);

      for vertex in triangle {
        sums[*vertex as usize] += normal;
      }
    }

    sums.into_iter().map(Vec3::into).collect()
  }

  /// Returns a normal at unit length, as glTF requires, or `None` when it has no direction.
  fn normalize(normal: [f32; 3]) -> Option<[f32; 3]> {
    let Vector3d { x, y, z } = Vector3d::from(normal).normalize_or_zero();

    // Neither zero, nor one that is not a number, nor one too short to be divided exactly has unit length.
    Some([x, y, z]).filter(|it| Vec3::from(*it).is_normalized())
  }

  /// Returns one attribute of every vertex.
  fn collect<T>(&self, attribute: impl Fn(&ModelVertex) -> T) -> Vec<T> {
    self.vertices.iter().map(attribute).collect()
  }
}
