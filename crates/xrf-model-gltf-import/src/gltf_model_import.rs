use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::json::mesh::{Mode, Semantic};
use xrf_gltf::{Accessor, Document, GltfFile, Primitive, Scene};
use xrf_math::glam::{DAffine3, DMat3, DVec3};
use xrf_mesh::Mesh;
use xrf_model_definition::HitShapeKind;

use crate::gltf_material_name::GltfMaterialName;
use crate::placed_node::PlacedNode;

/// Reads the models of glTF files into the types of the game.
pub struct GltfModelImport;

impl GltfModelImport {
  /// Most array elements that a model may draw: over a million triangles, and a few hundred megabytes once read. Nodes
  /// may share a mesh, so a small file could otherwise ask for any amount of memory.
  const MAX_ELEMENTS: usize = 1 << 23;

  /// Reads the parts that the scene of a file draws, each placed as its node is.
  ///
  /// # Errors
  ///
  /// Returns an error when the file draws nothing, or a part of it cannot be drawn as it is written.
  pub fn read_meshes(file: &GltfFile) -> XrfResult<Vec<Mesh>> {
    let document: &Document = file.get_document();
    let scene: Scene<'_> = document
      .default_scene()
      .or_else(|| document.scenes().next())
      .ok_or_else(|| XrfError::invalid("The glTF file has no scene, so nothing to draw"))?;
    let nodes: Vec<PlacedNode<'_>> = Self::list_drawn(&scene)?;
    let elements: usize = nodes
      .iter()
      .flat_map(|it| it.node.mesh())
      .flat_map(|it| it.primitives())
      .flat_map(|it| it.attributes().map(|(_, array)| array).chain(it.indices()))
      .fold(0, |total, array| total.saturating_add(array.count()));

    if elements > Self::MAX_ELEMENTS {
      return Err(XrfError::invalid(format!(
        "The glTF file draws {elements} array elements, more than the {} a model may have",
        Self::MAX_ELEMENTS
      )));
    }

    let mut meshes: Vec<Mesh> = Vec::new();

    for placed in &nodes {
      Self::read_node(file, placed, &mut meshes)?;
    }

    if meshes.is_empty() {
      return Err(XrfError::invalid("The glTF file has nothing to draw in its scene"));
    }

    Ok(meshes)
  }

  /// Lists the nodes of a scene that are no hit shapes, a parent before its children.
  fn list_drawn<'a>(scene: &Scene<'a>) -> XrfResult<Vec<PlacedNode<'a>>> {
    let mut waiting: Vec<PlacedNode<'a>> = scene
      .nodes()
      .map(|it| PlacedNode::new(it, &DAffine3::IDENTITY))
      .collect();
    let mut seen: HashSet<usize> = HashSet::default();
    let mut drawn: Vec<PlacedNode<'a>> = Vec::new();

    // Taken from the end, so that parts come in the order of the nodes.
    waiting.reverse();

    while let Some(placed) = waiting.pop() {
      // The format wants a tree, and nodes that go round would never end.
      if !seen.insert(placed.node.index()) {
        return Err(Self::refuse(&placed, "is in the scene twice"));
      }

      let children: usize = waiting.len();

      waiting.extend(placed.node.children().map(|it| PlacedNode::new(it, &placed.place)));
      waiting[children..].reverse();

      if !placed.get_name().starts_with(HitShapeKind::PREFIX) {
        drawn.push(placed);
      }
    }

    Ok(drawn)
  }

  /// Appends the parts of a node to `meshes`.
  fn read_node(file: &GltfFile, placed: &PlacedNode<'_>, meshes: &mut Vec<Mesh>) -> XrfResult {
    let Some(mesh) = placed.node.mesh() else {
      return Ok(());
    };

    if placed.node.skin().is_some() {
      return Err(Self::refuse(
        placed,
        "is moved by bones, and only rigid models are read",
      ));
    }

    if !placed.place.matrix3.determinant().is_normal() {
      return Err(Self::refuse(placed, "is scaled to nothing"));
    }

    for part in mesh.primitives() {
      meshes.push(Self::read_part(file, &part, &placed.place).map_err(|error| Self::refuse(placed, error))?);
    }

    Ok(())
  }

  /// Reads one part, whose error is phrased with its node as the subject.
  fn read_part(file: &GltfFile, part: &Primitive<'_>, place: &DAffine3) -> Result<Mesh, String> {
    if part.mode() != Mode::Triangles {
      return Err(String::from("has a part that is no list of triangles"));
    }

    let positions: Vec<[f32; 3]> = Self::read_vectors(file, part, &Semantic::Positions, "positions")?
      .into_iter()
      .map(|it| Self::mirror(place.transform_point3(Self::widen(it))))
      .collect();
    let normals: Vec<[f32; 3]> = Self::read_vectors(file, part, &Semantic::Normals, "normals")?;

    if !positions.as_flattened().iter().all(|it| it.is_finite()) {
      return Err(String::from("is placed too far away to draw"));
    }

    // Normals stay square to a surface that its node scales unevenly.
    let turn: DMat3 = place.matrix3.inverse().transpose();
    let mut indices: Vec<u32> = match part.indices() {
      Some(indices) => file.read_indices(&indices).map_err(|error| error.to_string())?,
      None => (0..positions.len() as u32).collect(),
    };

    // The game's space is a mirror image of glTF's, and a node that mirrors its mesh undoes that.
    if place.matrix3.determinant() > 0.0 {
      for [_, second, third] in indices.as_chunks_mut::<3>().0 {
        std::mem::swap(second, third);
      }
    }

    Ok(Mesh {
      material: part
        .material()
        .name()
        .map(|it| GltfMaterialName::strip_copy_number(it).to_owned()),
      positions,
      normals: normals
        .into_iter()
        .map(|it| Self::mirror((turn * Self::widen(it)).normalize_or_zero()))
        .collect(),
      tangents: None,
      uvs: Self::read_vectors(file, part, &Semantic::TexCoords(0), "texture coordinates")?,
      skin: None,
      indices,
      detail_levels: Vec::new(),
    })
  }

  /// Reads an attribute of `N` numbers a vertex, named `name` in messages.
  fn read_vectors<const N: usize>(
    file: &GltfFile,
    part: &Primitive<'_>,
    semantic: &Semantic,
    name: &str,
  ) -> Result<Vec<[f32; N]>, String> {
    let accessor: Accessor<'_> = part.get(semantic).ok_or_else(|| format!("has a part without {name}"))?;

    if accessor.dimensions().multiplicity() != N {
      return Err(format!("has {name} that are not {N} numbers each"));
    }

    let numbers: Vec<f32> = file.read_numbers(&accessor).map_err(|error| error.to_string())?;

    if !numbers.iter().all(|it| it.is_finite()) {
      return Err(format!("has {name} that are no finite numbers"));
    }

    Ok(numbers.as_chunks::<N>().0.to_vec())
  }

  fn widen([x, y, z]: [f32; 3]) -> DVec3 {
    DVec3::new(x.into(), y.into(), z.into())
  }

  /// Takes a position or a direction from glTF's space into the game's.
  fn mirror(vector: DVec3) -> [f32; 3] {
    // Subtracted rather than negated, so that no zero gets a sign.
    [(0.0 - vector.x) as f32, vector.y as f32, vector.z as f32]
  }

  fn refuse(placed: &PlacedNode<'_>, reason: impl std::fmt::Display) -> XrfError {
    XrfError::invalid(format!("{} {reason}", placed.get_name()))
  }
}
