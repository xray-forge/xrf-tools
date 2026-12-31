use xrf_gltf::json::accessor::Type;
use xrf_gltf::json::mesh::Semantic;
use xrf_gltf::{Accessor, GltfFile, Primitive};

/// Arrays of one part of a glTF mesh. An error is phrased with the part's node as the subject.
pub(crate) struct PartArrays<'a> {
  pub(crate) file: &'a GltfFile,
  pub(crate) part: Primitive<'a>,
}

impl PartArrays<'_> {
  /// Most vertices of a part, which 16-bit indices reach.
  const MAX_VERTICES: usize = 1 << 16;

  /// Reads an attribute of `N` numbers a vertex, named `name` in messages.
  pub(crate) fn read_vectors<const N: usize>(&self, semantic: &Semantic, name: &str) -> Result<Vec<[f32; N]>, String> {
    let numbers: Vec<f32> = self
      .file
      .read_numbers(&self.find::<N>(semantic, name)?)
      .map_err(|error| error.to_string())?;

    if !numbers.iter().all(|it| it.is_finite()) {
      return Err(format!("has {name} that are no finite numbers"));
    }

    Ok(numbers.as_chunks::<N>().0.to_vec())
  }

  /// Reads an attribute of `N` whole numbers a vertex, named `name` in messages.
  pub(crate) fn read_indices<const N: usize>(&self, semantic: &Semantic, name: &str) -> Result<Vec<[u32; N]>, String> {
    let numbers: Vec<u32> = self
      .file
      .read_indices(&self.find::<N>(semantic, name)?)
      .map_err(|error| error.to_string())?;

    Ok(numbers.as_chunks::<N>().0.to_vec())
  }

  /// Reads the vertices of each triangle in turn, for a part of `count` vertices.
  pub(crate) fn read_triangles(&self, count: usize) -> Result<Vec<u32>, String> {
    if count > Self::MAX_VERTICES {
      return Err(format!(
        "has a part of {count} vertices, more than the {} a part may have",
        Self::MAX_VERTICES
      ));
    }

    let indices: Vec<u32> = match self.part.indices() {
      None => (0..count as u32).collect(),
      Some(indices) if indices.dimensions() == Type::Scalar => {
        self.file.read_indices(&indices).map_err(|error| error.to_string())?
      }
      Some(_) => return Err(String::from("has a part whose triangles are no list of vertices")),
    };

    if indices.is_empty() || !indices.len().is_multiple_of(3) {
      return Err(String::from("has a part that is no whole number of triangles"));
    }

    match indices.iter().find(|it| **it as usize >= count) {
      Some(vertex) => Err(format!(
        "has a part of {count} vertices with a triangle on vertex {vertex}"
      )),
      None => Ok(indices),
    }
  }

  fn find<const N: usize>(&self, semantic: &Semantic, name: &str) -> Result<Accessor<'_>, String> {
    let accessor: Accessor<'_> = self
      .part
      .get(semantic)
      .ok_or_else(|| format!("has a part without {name}"))?;

    if accessor.dimensions().multiplicity() != N {
      return Err(format!("has {name} that are not {N} numbers each"));
    }

    Ok(accessor)
  }
}
