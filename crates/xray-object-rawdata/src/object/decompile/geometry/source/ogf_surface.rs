use xray_level::DetailModel;
use xray_ogf::{OgfFile, OgfVertexData};
use xrf_error::{XrfError, XrfResult};

use crate::object::decompile::geometry::source::collapsed_mapping::CollapsedMapping;
use crate::object::decompile::geometry::source::level_visual_geometry::LevelVisualGeometry;
use crate::object::decompile::geometry::source::ogf_corner::OgfCorner;
use crate::object::decompile::geometry::source::surface_dress::SurfaceDress;

/// Surface read back from one compiled visual, with its full-detail triangles.
///
/// The export writes one child per surface (`CExportSkeleton::SSplit`) and merges surfaces that share texture and
/// shader. A level's visual stores its vertices in `level.geom` instead.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OgfSurface {
  pub(crate) texture: String,
  pub(crate) shader: String,
  /// Compiler shader and game material, the editor's defaults unless inferred from a level.
  pub(crate) dress: SurfaceDress,
  pub(crate) triangles: Vec<[OgfCorner; 3]>,
}

impl OgfSurface {
  /// Collects every child of `file` that draws geometry, depth first in stored order.
  ///
  /// These are the skinned children of a skeleton, or the geometry of a static visual and of its hierarchy's children.
  ///
  /// # Errors
  ///
  /// Returns an error for a child whose vertex layout is not decoded or stores no normal or texture coordinate, or for
  /// an index past its child's vertices.
  pub(crate) fn collect(file: &OgfFile) -> XrfResult<Vec<Self>> {
    let mut surfaces: Vec<Self> = Vec::new();

    Self::collect_into(file, &mut surfaces)?;

    Ok(surfaces)
  }

  fn collect_into(file: &OgfFile, surfaces: &mut Vec<Self>) -> XrfResult {
    if let (Some(texture), Some(geometry)) = (&file.texture, &file.geometry) {
      let corners: Vec<OgfCorner> = match &geometry.vertices {
        Some(OgfVertexData::Skinned(vertices)) => vertices.iter().map(OgfCorner::from).collect(),
        Some(OgfVertexData::Static(vertices)) => vertices.iter().map(OgfCorner::try_from).collect::<XrfResult<_>>()?,
        None => {
          return Err(XrfError::unsupported("An OGF child's vertex layout is not decoded"));
        }
      };

      let indices: &[u16] = Self::get_full_detail_indices(file, geometry.indices.as_deref().unwrap_or_default())?;

      surfaces.push(Self {
        texture: texture.texture_name.clone(),
        shader: texture.shader_name.clone(),
        dress: SurfaceDress::default(),
        triangles: Self::list_triangles(&corners, indices)?,
      });
    }

    for child in file.children.iter().flat_map(|children| &children.nested) {
      Self::collect_into(child, surfaces)?;
    }

    Ok(())
  }

  /// Reads the surface of a level visual, its normals a byte a component.
  ///
  /// A triangle whose stored base coordinates collapsed to a point is given a span again ([`CollapsedMapping`]).
  ///
  /// # Errors
  ///
  /// Returns an error for an index past the visual's vertices.
  pub(crate) fn of_level(geometry: &LevelVisualGeometry) -> XrfResult<Self> {
    let corners: Vec<OgfCorner> = geometry.vertices.iter().map(OgfCorner::from).collect();

    Ok(Self {
      texture: geometry.texture.clone(),
      shader: geometry.shader.clone(),
      dress: geometry.dress.clone(),
      triangles: Self::list_triangles(&corners, &geometry.indices)?
        .into_iter()
        .map(CollapsedMapping::spread)
        .collect(),
    })
  }

  /// Reads the surface of a detail model, whose vertices store no normal.
  ///
  /// # Errors
  ///
  /// Returns an error for an index past the model's vertices.
  pub(crate) fn of_detail(model: &DetailModel) -> XrfResult<Self> {
    let corners: Vec<OgfCorner> = model.vertices.iter().map(OgfCorner::from).collect();

    Ok(Self {
      texture: model.texture.clone(),
      shader: model.shader.clone(),
      dress: SurfaceDress::default(),
      triangles: Self::list_triangles(&corners, &model.indices)?,
    })
  }

  /// Returns the surface with each triangle halved through the middle of its longest edge, winding kept.
  ///
  /// It covers the same area in twice the faces. A triangle and its mirror share their longest edge, so they halve
  /// alike and still fold into two-sided faces.
  pub(crate) fn halve(&self) -> Self {
    let length = |first: &OgfCorner, second: &OgfCorner| (&first.position - &second.position).length();

    Self {
      triangles: self
        .triangles
        .iter()
        .flat_map(|triangle| {
          let longest: usize = (0..3)
            .max_by(|first, second| {
              let edge = |start: &usize| length(&triangle[*start], &triangle[(*start + 1) % 3]);

              edge(first).total_cmp(&edge(second))
            })
            .unwrap_or(0);
          let [start, end, opposite] = [0, 1, 2].map(|offset| triangle[(longest + offset) % 3]);
          let middle: OgfCorner = start.interpolate(&end);

          [[start, middle, opposite], [middle, end, opposite]]
        })
        .collect(),
      ..self.clone()
    }
  }

  /// Returns the triangles of `indices` over `corners`, three indices each.
  fn list_triangles(corners: &[OgfCorner], indices: &[u16]) -> XrfResult<Vec<[OgfCorner; 3]>> {
    let corner = |index: u16| -> XrfResult<OgfCorner> {
      corners
        .get(usize::from(index))
        .copied()
        .ok_or_else(|| XrfError::invalid(format!("Index {index} is past its visual's {} vertices", corners.len())))
    };

    indices
      .as_chunks::<3>()
      .0
      .iter()
      .map(|[a, b, c]| Ok([corner(*a)?, corner(*b)?, corner(*c)?]))
      .collect()
  }

  /// Returns the indices of the most detailed sliding window (`FProgressive`'s window 0), or all where there is none.
  fn get_full_detail_indices<'a>(file: &OgfFile, indices: &'a [u16]) -> XrfResult<&'a [u16]> {
    let Some(window) = file.swi_data.as_ref().and_then(|swi| swi.windows.first()) else {
      return Ok(indices);
    };

    let start: usize = usize::try_from(window.offset)
      .map_err(|_| XrfError::invalid("A sliding window's offset is past the platform's range"))?;
    let end: usize = start + usize::from(window.num_tris) * 3;

    indices.get(start..end).ok_or_else(|| {
      XrfError::invalid(format!(
        "The full-detail sliding window reaches index {end}, past the child's {} indices",
        indices.len()
      ))
    })
  }
}
