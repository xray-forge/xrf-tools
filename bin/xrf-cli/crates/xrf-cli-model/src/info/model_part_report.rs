use serde::Serialize;
use xrf_error::XrfResult;
use xrf_gltf::json::mesh::{Mode, Semantic};
use xrf_gltf::{Accessor, GltfFile, Primitive};
use xrf_math::glam::{DAffine3, DVec3};
use xrf_model_gltf_import::PlacedNode;

use crate::info::number_text::NumberText;

/// Part of a glTF model that has one material, or a hit shape of it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelPartReport {
  pub(crate) node: String,
  pub(crate) material: Option<String>,
  /// Name of the bone that it moves with whole. One with a skin has none.
  bone: Option<String>,
  pub(crate) vertices: usize,
  pub(crate) triangles: usize,
  /// Square metres of its triangles.
  surface_area: f64,
  /// Area of its triangles on the texture, whose own is 1.
  texture_area: f64,
  /// Least and greatest place of its vertices in metres: in the scene, or in the mesh's own space when it has a skin.
  bounds: Option<[[f64; 3]; 2]>,
}

impl ModelPartReport {
  /// Measures a part of the mesh of `placed`, which is on `bone`.
  ///
  /// # Errors
  ///
  /// Returns an error when an array of it does not read.
  pub(crate) fn read(
    file: &GltfFile,
    placed: &PlacedNode<'_>,
    bone: Option<&str>,
    part: &Primitive<'_>,
  ) -> XrfResult<Self> {
    // The bones of its skin place a mesh that has one, wherever its node is.
    let (place, bone): (DAffine3, Option<&str>) = match placed.node.skin() {
      Some(_) => (DAffine3::IDENTITY, None),
      None => (placed.place, bone),
    };
    let coordinates: u32 = part
      .material()
      .pbr_metallic_roughness()
      .base_color_texture()
      .map_or(0, |it| it.tex_coord());
    let vertices: Vec<DVec3> = Self::read_points::<3>(file, part.get(&Semantic::Positions))?
      .into_iter()
      .map(|it| place.transform_point3(it))
      .collect();
    let on_texture: Vec<DVec3> = Self::read_points::<2>(file, part.get(&Semantic::TexCoords(coordinates)))?;
    let corners: Vec<u32> = match part.indices() {
      Some(indices) => file.read_indices(&indices)?,
      None => (0..vertices.len() as u32).collect(),
    };
    let triangles: Vec<[u32; 3]> = Self::list_triangles(part.mode(), &corners);

    Ok(Self {
      node: String::from(placed.get_name()),
      material: part.material().name().map(String::from),
      bone: bone.map(String::from),
      vertices: vertices.len(),
      triangles: triangles.len(),
      surface_area: Self::measure_area(&triangles, &vertices),
      texture_area: Self::measure_area(&triangles, &on_texture),
      bounds: vertices
        .iter()
        .filter(|it| it.is_finite())
        .map(|it| [*it, *it])
        .reduce(|[least, greatest], [it, _]| [least.min(it), greatest.max(it)])
        .map(|it| it.map(|it| it.to_array())),
    })
  }

  /// Formats a drawn part as a line of its name and one for each thing that an edit changes.
  pub(crate) fn format_lines(&self) -> Vec<String> {
    vec![
      format!("  {}", self.format_name()),
      format!("    {} vertices, {} triangles", self.vertices, self.triangles),
      format!(
        "    surface {} m2, on the texture {}",
        NumberText::format(self.surface_area, 4),
        NumberText::format(self.texture_area, 3)
      ),
      format!("    {}", self.format_bounds()),
    ]
  }

  /// Formats a hit shape as a line.
  pub(crate) fn format_shape(&self) -> String {
    format!(
      "  {}: {}surface {} m2, {}",
      self.node,
      self
        .bone
        .as_ref()
        .map(|it| format!("on bone {it}, "))
        .unwrap_or_default(),
      NumberText::format(self.surface_area, 4),
      self.format_bounds()
    )
  }

  fn format_name(&self) -> String {
    format!(
      "{} on {}{}",
      self.material.as_deref().unwrap_or("no material"),
      self.node,
      self
        .bone
        .as_ref()
        .map(|it| format!(", on bone {it}"))
        .unwrap_or_default()
    )
  }

  fn format_bounds(&self) -> String {
    self.bounds.map_or_else(
      || String::from("no vertices"),
      |[least, greatest]| {
        format!(
          "from {} to {}",
          NumberText::format_place(least),
          NumberText::format_place(greatest)
        )
      },
    )
  }

  /// Reads the points of an array of `N` numbers each, none without the array.
  fn read_points<const N: usize>(file: &GltfFile, array: Option<Accessor<'_>>) -> XrfResult<Vec<DVec3>> {
    let numbers: Vec<f32> = array.map(|it| file.read_numbers(&it)).transpose()?.unwrap_or_default();

    Ok(
      numbers
        .as_chunks::<N>()
        .0
        .iter()
        .map(|point| {
          let read = |axis: usize| point.get(axis).copied().map_or(0.0, f64::from);

          DVec3::new(read(0), read(1), read(2))
        })
        .collect(),
    )
  }

  /// Lists the triangles that `corners` draw. Points and lines have none.
  fn list_triangles(mode: Mode, corners: &[u32]) -> Vec<[u32; 3]> {
    match mode {
      Mode::Triangles => corners.as_chunks::<3>().0.to_vec(),
      Mode::TriangleStrip => corners.array_windows::<3>().copied().collect(),
      Mode::TriangleFan => corners
        .split_first()
        .map(|(first, others)| {
          others
            .array_windows::<2>()
            .map(|[second, third]| [*first, *second, *third])
            .collect()
        })
        .unwrap_or_default(),
      Mode::Points | Mode::Lines | Mode::LineLoop | Mode::LineStrip => Vec::new(),
    }
  }

  /// Returns the area of `triangles` between `points`. One that names a point which is not there has none.
  fn measure_area(triangles: &[[u32; 3]], points: &[DVec3]) -> f64 {
    triangles
      .iter()
      .filter_map(|triangle| {
        let [first, second, third]: [Option<&DVec3>; 3] = triangle.map(|it| points.get(it as usize));

        Some((*second? - *first?).cross(*third? - *first?).length() / 2.0)
      })
      .fold(0.0, |sum: f64, it: f64| sum + it)
  }
}
