use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfBuilder;
use xrf_gltf::json::mesh::{Mode, Primitive, Semantic};
use xrf_gltf::json::validation::Checked;
use xrf_gltf::json::{Accessor, Index, Material};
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
  /// Vertices of the source whose texture coordinates were not numbers, and are now zero.
  pub(crate) repaired: usize,
}

impl ModelGeometry {
  /// Reads the `drawn` range of one part's mesh.
  ///
  /// X-Ray also splits a vertex where its tangents differ. Those are not kept, so equal vertices become one.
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

    for source in sources {
      let source: usize = *source as usize;

      if let Some(place) = placed[source] {
        indices.push(place);

        continue;
      }

      // Shipped models have a few that are not numbers, which smear the texture over a triangle or two.
      let coordinates: [f32; 2] = if mesh.uvs[source].iter().all(|it| it.is_finite()) {
        mesh.uvs[source]
      } else {
        repaired += 1;

        [0.0; 2]
      };
      let mut vertex: ModelVertex = ModelVertex::new(mesh.positions[source], mesh.normals[source], coordinates)?;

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

  /// Returns one attribute of every vertex.
  fn collect<T>(&self, attribute: impl Fn(&ModelVertex) -> T) -> Vec<T> {
    self.vertices.iter().map(attribute).collect()
  }
}
