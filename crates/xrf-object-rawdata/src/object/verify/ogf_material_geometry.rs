use xrf_collections::HashMap;
use xrf_math::{Affine3d, Vector3d};
use xrf_ogf::{OgfFile, OgfVertexData};

use crate::object::verify::material_vertex::MaterialVertex;
use crate::object::verify::ogf_material_comparison::OgfMaterialComparison;
use crate::object::verify::position_key::PositionKey;

/// Every vertex and full-detail face an OGF draws with one texture and shader, over all its children drawing with them:
/// how a surface spreads over children is the exporter's choice, and the engine draws any spread alike.
pub(crate) struct OgfMaterialGeometry<'a> {
  pub(crate) texture: &'a str,
  pub(crate) shader: &'a str,
  /// The children drawing with them.
  pub(crate) children: usize,
  /// Those of the children that shed faces at a distance, by more sliding windows than the full detail.
  pub(crate) progressive_children: usize,
  /// Their vertices, child after child.
  pub(crate) vertices: Vec<MaterialVertex>,
  /// Their faces over [`Self::vertices`].
  pub(crate) faces: Vec<[u32; 3]>,
}

impl<'a> OgfMaterialGeometry<'a> {
  /// Normals within this of each other are one normal.
  const NORMAL_TOLERANCE: f32 = 1e-3;
  /// Texture coordinates this close to a whole number of tiles apart are one coordinate.
  const TEXTURE_TOLERANCE: f32 = 1e-4;
  /// Weights within this of each other are one weight.
  const WEIGHT_TOLERANCE: f32 = 1e-3;

  /// The geometry of each texture and shader that `file` and its children draw, skinned or static, in the order each
  /// is first stored.
  pub(crate) fn collect(file: &'a OgfFile) -> Vec<Self> {
    let mut materials: Vec<Self> = Vec::new();

    Self::collect_into(file, &mut materials);

    materials
  }

  fn collect_into(file: &'a OgfFile, materials: &mut Vec<Self>) {
    if let (Some(texture), Some(geometry)) = (&file.texture, &file.geometry) {
      let vertices: Vec<MaterialVertex> = match &geometry.vertices {
        Some(OgfVertexData::Skinned(vertices)) => vertices.iter().map(MaterialVertex::from).collect(),
        Some(OgfVertexData::Static(vertices)) => vertices.iter().map(MaterialVertex::from).collect(),
        None => Vec::new(),
      };
      let indices: &[u16] = geometry.indices.as_deref().unwrap_or_default();
      // A progressive child draws its full detail through its first sliding window.
      let drawn: &[u16] = file
        .swi_data
        .as_ref()
        .and_then(|swi| swi.windows.first())
        .and_then(|window| {
          let start: usize = usize::try_from(window.offset).ok()?;

          indices.get(start..start + usize::from(window.num_tris) * 3)
        })
        .unwrap_or(indices);
      let index: usize = materials
        .iter()
        .position(|it| it.texture == texture.texture_name && it.shader == texture.shader_name)
        .unwrap_or_else(|| {
          materials.push(Self {
            texture: &texture.texture_name,
            shader: &texture.shader_name,
            children: 0,
            progressive_children: 0,
            vertices: Vec::new(),
            faces: Vec::new(),
          });

          materials.len() - 1
        });
      let material: &mut Self = &mut materials[index];
      let first: u32 = u32::try_from(material.vertices.len()).expect("an OGF's vertices are numbered in 32 bits");

      material.children += 1;
      material.progressive_children += usize::from(file.swi_data.as_ref().is_some_and(|swi| swi.windows.len() > 1));
      // A face naming a vertex its child lacks draws nothing, and would name another child's once numbered after it.
      material.faces.extend(
        drawn
          .as_chunks::<3>()
          .0
          .iter()
          .filter(|face| face.iter().all(|vertex| usize::from(*vertex) < vertices.len()))
          .map(|face| face.map(|vertex| first + u32::from(vertex))),
      );
      material.vertices.extend(vertices);
    }

    for child in file.children.iter().flat_map(|children| &children.nested) {
      Self::collect_into(child, materials);
    }
  }

  /// How this compiled geometry compares with `reference`: its vertices by position, normal, texture coordinate and
  /// weights, and the faces either draws by their corners' positions in winding order, each with corners like the
  /// other's. Faces lying on one another are so held to each other, and one of several layers lost is found.
  ///
  /// Each face is compared once, its mirror apart, since the static export writes two-sided faces again. A face with two
  /// corners at one position, which `VPack` leaves on either side alone, draws nothing and is compared on neither.
  pub(crate) fn compare(&self, reference: &Self) -> OgfMaterialComparison {
    let mut comparison: OgfMaterialComparison = OgfMaterialComparison::default();
    let by_position: HashMap<PositionKey, Vec<&MaterialVertex>> = reference.by_position();

    for vertex in &self.vertices {
      let candidates: &[&MaterialVertex] = by_position
        .get(&Self::position_key(&vertex.position))
        .map_or(&[], Vec::as_slice);

      if candidates
        .iter()
        .any(|candidate| Self::is_same_vertex(vertex, candidate))
      {
        comparison.vertices_matched += 1;
      } else if candidates
        .iter()
        .any(|candidate| Self::is_same_vertex_apart_from_normal(vertex, candidate))
      {
        comparison.vertices_normal_only += 1;
      }
    }

    let mut drawn: HashMap<[PositionKey; 3], Vec<[&MaterialVertex; 3]>> = self.layers();

    drawn.retain(|triangle, _| !Self::is_flat(triangle));

    for (triangle, layers) in reference.layers() {
      if Self::is_flat(&triangle) {
        comparison.reference_flat_faces += 1;
      } else if let Some(own) = drawn.remove(&triangle) {
        if Self::is_every_layer_among(&own, &layers) && Self::is_every_layer_among(&layers, &own) {
          comparison.faces_matched += 1;
        } else {
          comparison.faces_altered += 1;
        }
      } else {
        comparison.faces_missing += 1;
      }
    }

    comparison.faces_extra = drawn.len();

    comparison
  }

  /// Whether a triangle has two corners at one position, so draws nothing.
  fn is_flat(triangle: &[PositionKey; 3]) -> bool {
    triangle[0] == triangle[1] || triangle[1] == triangle[2] || triangle[0] == triangle[2]
  }

  pub(crate) fn position_key(position: &Vector3d) -> PositionKey {
    [position.x.to_bits(), position.y.to_bits(), position.z.to_bits()]
  }

  /// Its vertices by where they stand.
  fn by_position(&self) -> HashMap<PositionKey, Vec<&MaterialVertex>> {
    let mut by_position: HashMap<PositionKey, Vec<&MaterialVertex>> = HashMap::new();

    for vertex in &self.vertices {
      by_position
        .entry(Self::position_key(&vertex.position))
        .or_default()
        .push(vertex);
    }

    by_position
  }

  /// Its faces by the positions of their corners in winding order, each turned to start at its lowest position, so a
  /// face matches whatever corner it starts at and its vertices' numbering, and its mirror does not; a face naming a
  /// vertex past them is left out. Faces on one triangle are its layers.
  fn layers(&self) -> HashMap<[PositionKey; 3], Vec<[&MaterialVertex; 3]>> {
    let mut layers: HashMap<[PositionKey; 3], Vec<[&MaterialVertex; 3]>> = HashMap::new();

    for face in &self.faces {
      let [Some(a), Some(b), Some(c)] = face.map(|index| self.vertices.get(index as usize)) else {
        continue;
      };
      let corners: [&MaterialVertex; 3] = [a, b, c];
      let positions: [PositionKey; 3] = corners.map(|corner| Self::position_key(&corner.position));
      let start: usize = (0..3).min_by_key(|index| positions[*index]).unwrap_or(0);

      layers
        .entry(std::array::from_fn(|index| positions[(start + index) % 3]))
        .or_default()
        .push(std::array::from_fn(|index| corners[(start + index) % 3]));
    }

    layers
  }

  /// How many distinct faces it draws, those lying on one another counted once and a mirror apart.
  pub(crate) fn count_faces(&self) -> usize {
    self.layers().len()
  }

  /// Whether each of `layers` has one of `others` with the same corners.
  fn is_every_layer_among(layers: &[[&MaterialVertex; 3]], others: &[[&MaterialVertex; 3]]) -> bool {
    layers.iter().all(|layer| {
      others.iter().any(|other| {
        layer
          .iter()
          .zip(other)
          .all(|(own, other)| Self::is_same_vertex(own, other))
      })
    })
  }

  /// Its faces placed in the world by `frame`, each its corners in winding order, their positions placed and their
  /// normals turned, and following no bone. A face naming a vertex past them is left out, as is one with two corners at
  /// one position, which draws nothing.
  pub(crate) fn get_placed_faces(&self, frame: &Affine3d) -> Vec<[MaterialVertex; 3]> {
    self
      .faces
      .iter()
      .filter_map(|face| {
        let [Some(a), Some(b), Some(c)] = face.map(|index| self.vertices.get(index as usize)) else {
          return None;
        };
        let corners: [&MaterialVertex; 3] = [a, b, c];

        (!Self::is_flat(&corners.map(|corner| Self::position_key(&corner.position)))).then(|| {
          corners.map(|corner| MaterialVertex {
            position: frame.transform_point(&corner.position),
            normal: frame.transform_direction(&corner.normal),
            texture_coordinate: corner.texture_coordinate,
            bones: Vec::new(),
          })
        })
      })
      .collect()
  }

  /// Whether two vertices standing at one position are one vertex to the engine: the same normal, and alike
  /// [apart from it](Self::is_same_vertex_apart_from_normal).
  pub(crate) fn is_same_vertex(first: &MaterialVertex, second: &MaterialVertex) -> bool {
    Self::is_same_normal(first, second) && Self::is_same_vertex_apart_from_normal(first, second)
  }

  /// Whether two vertices have one normal.
  fn is_same_normal(first: &MaterialVertex, second: &MaterialVertex) -> bool {
    first
      .normal
      .to_array()
      .iter()
      .zip(second.normal.to_array())
      .all(|(a, b)| (a - b).abs() <= Self::NORMAL_TOLERANCE)
  }

  /// Whether two vertices have the same texture coordinate modulo whole tiles: draw one texel.
  pub(crate) fn is_same_texture_coordinate(first: &MaterialVertex, second: &MaterialVertex) -> bool {
    let is_whole_tiles = |first: f32, second: f32| {
      let delta: f32 = first - second;

      // A face its exporter could not map stores no number, which a round trip keeps and no comparison finds equal.
      (delta - delta.round()).abs() <= Self::TEXTURE_TOLERANCE || (first.is_nan() && second.is_nan())
    };

    is_whole_tiles(first.texture_coordinate.x, second.texture_coordinate.x)
      && is_whole_tiles(first.texture_coordinate.y, second.texture_coordinate.y)
  }

  /// Whether two vertices standing at one position have the same texture coordinate, and the same bones with their
  /// weights: drawn and moved alike, perhaps shaded otherwise.
  pub(crate) fn is_same_vertex_apart_from_normal(first: &MaterialVertex, second: &MaterialVertex) -> bool {
    Self::is_same_texture_coordinate(first, second)
      && first.bones.len() == second.bones.len()
      && first
        .bones
        .iter()
        .zip(&second.bones)
        .all(|(own, other)| own.bone == other.bone && (own.weight - other.weight).abs() <= Self::WEIGHT_TOLERANCE)
  }
}
