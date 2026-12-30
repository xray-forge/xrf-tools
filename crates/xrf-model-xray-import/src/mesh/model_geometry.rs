use bytemuck::Pod;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfBuilder;
use xrf_gltf::json::mesh::{Mode, Primitive, Semantic};
use xrf_gltf::json::validation::Checked;
use xrf_gltf::json::{Accessor, Index, Material};
use xrf_visual::{VisualDrawRange, VisualGeometry, VisualSection};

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
  /// Reads one part out of the packed `buffer`.
  ///
  /// X-Ray also splits a vertex where its tangents differ. Those are not kept, so equal vertices become one.
  ///
  /// # Errors
  ///
  /// Returns an error when glTF cannot hold a vertex, or the part has more of them than its indices can name.
  pub(crate) fn read(geometry: &VisualGeometry, buffer: &[u8]) -> XrfResult<Self> {
    let positions: Vec<[f32; 3]> = Self::read_section(buffer, geometry.positions);
    let normals: Vec<[f32; 3]> = Self::read_section(buffer, geometry.normals);
    let coordinates: Vec<[f32; 2]> = Self::read_section(buffer, geometry.uvs);
    let joints: Option<Vec<[u16; ModelVertex::LINKS]>> =
      geometry.skin.as_ref().map(|it| Self::read_section(buffer, it.indices));
    let weights: Option<Vec<[f32; ModelVertex::LINKS]>> =
      geometry.skin.as_ref().map(|it| Self::read_section(buffer, it.weights));
    let VisualDrawRange { start, count } = geometry.get_default_level();
    let mut indices: Vec<u16> =
      Self::read_section::<u16>(buffer, geometry.indices)[start as usize..(start + count) as usize].to_vec();
    let mut vertices: Vec<ModelVertex> = Vec::new();
    let mut repaired: usize = 0;
    // Place of each source vertex once a triangle has used it, and of each distinct one.
    let mut placed: Vec<Option<u16>> = vec![None; positions.len()];
    let mut distinct: HashMap<[u32; 14], u16> = HashMap::default();

    for index in &mut indices {
      let source: usize = usize::from(*index);

      if let Some(place) = placed[source] {
        *index = place;

        continue;
      }

      // Shipped models have a few that are not numbers, which smear the texture over a triangle or two.
      let coordinates: [f32; 2] = if coordinates[source].iter().all(|it| it.is_finite()) {
        coordinates[source]
      } else {
        repaired += 1;

        [0.0; 2]
      };
      let mut vertex: ModelVertex = ModelVertex::new(positions[source], normals[source], coordinates)?;

      if let (Some(joints), Some(weights)) = (&joints, &weights) {
        vertex = vertex.with_links(joints[source], weights[source])?;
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
      *index = place;
    }

    Ok(Self {
      vertices,
      is_skinned: joints.is_some(),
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

  /// Copies one array out of the packed buffer, whose sections need not be aligned.
  fn read_section<T: Pod>(buffer: &[u8], section: VisualSection) -> Vec<T> {
    let start: usize = section.byte_offset as usize;

    bytemuck::pod_collect_to_vec(&buffer[start..start + section.byte_length as usize])
  }
}
