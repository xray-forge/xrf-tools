use std::fmt::{Display, Formatter, Result as FmtResult};

use xray_chunk::InMemoryChunkDataSource;
use xray_level::{LevelFile, LevelGeomSource, LevelShaderEntry, LevelVertex, LevelVisual};
use xrf_collections::HashMap;
use xrf_dds::DdsFile;
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;

use crate::compare::light_spread::LightSpread;

/// Compares two compiles of one level by the light on its surfaces, wherever each compile put its lightmaps.
///
/// A bake shrinks a chart whose light is even enough, so one step of light moves every chart packed after it. Two bakes
/// that look alike therefore differ in most lightmap bytes and in the lightmap coordinates of `level.geom`.
pub(super) struct LevelLightComparer;

impl LevelLightComparer {
  const LEVEL: &'static str = "level";
  const GEOMETRY: &'static str = "level.geom";
  const LIGHTMAP_PREFIX: &'static str = "lmap#";

  /// Sample points of a lightmapped face, as weights of its corners: the middle, and halfway from it to each corner.
  const SAMPLES: [[f32; 3]; 4] = [
    [1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0],
    [2.0 / 3.0, 1.0 / 6.0, 1.0 / 6.0],
    [1.0 / 6.0, 2.0 / 3.0, 1.0 / 6.0],
    [1.0 / 6.0, 1.0 / 6.0, 2.0 / 3.0],
  ];

  /// Returns whether the file `name` of a level's directory holds its light: the render geometry or a lightmap page.
  pub(super) fn is_light_file(name: &str) -> bool {
    name == Self::GEOMETRY
      || (name.starts_with(Self::LIGHTMAP_PREFIX)
        && std::path::Path::new(name)
          .extension()
          .is_some_and(|extension| extension.eq_ignore_ascii_case("dds")))
  }

  /// Compares the light of two levels, whose files `read` and `reference` return by name.
  ///
  /// Each lightmapped face is sampled at [`Self::SAMPLES`] through its own lightmap coordinates and pages, filtered as
  /// in the game. Each vertex of the other faces is compared by its colour, sun and sky.
  ///
  /// Returns `None` when either level has no render geometry, when their geometry differs, or when a surface is lit by
  /// vertices in one and by lightmaps in the other, or by a different number of pages.
  ///
  /// # Errors
  ///
  /// Returns an error when a file of either level does not read, or a lightmap it names is missing.
  pub(super) fn compare(
    read: impl Fn(&str) -> XrfResult<Option<Vec<u8>>>,
    reference: impl Fn(&str) -> XrfResult<Option<Vec<u8>>>,
  ) -> XrfResult<Option<LevelLightComparison>> {
    let (Some(ours), Some(theirs)) = (LitLevel::read(&read)?, LitLevel::read(&reference)?) else {
      return Ok(None);
    };

    if ours.visuals.len() != theirs.visuals.len() {
      return Ok(None);
    }

    let mut comparison: LevelLightComparison = LevelLightComparison::default();

    for (visual, other) in ours.visuals.iter().zip(&theirs.visuals) {
      let (Some(container), Some(other_container)) = (&visual.geometry, &other.geometry) else {
        if visual.geometry.is_some() != other.geometry.is_some() {
          return Ok(None);
        }

        continue;
      };
      let read_vertices = |level: &LitLevel, container: &xray_ogf::OgfGeometryContainerChunk| {
        level.geometry.read_vertices(
          container.vertex_buffer_id,
          container.vertex_base,
          container.vertex_count,
        )
      };
      let (vertices, other_vertices) = (
        read_vertices(&ours, container)?,
        read_vertices(&theirs, other_container)?,
      );
      let indices: Vec<u16> =
        ours
          .geometry
          .read_indices(container.index_buffer_id, container.index_base, container.index_count)?;

      if vertices.len() != other_vertices.len()
        || vertices
          .iter()
          .zip(&other_vertices)
          .any(|(vertex, other)| vertex.position != other.position)
        || indices
          != theirs.geometry.read_indices(
            other_container.index_buffer_id,
            other_container.index_base,
            other_container.index_count,
          )?
      {
        return Ok(None);
      }

      let (pages, other_pages) = (ours.get_pages(visual)?, theirs.get_pages(other)?);

      // Lit by vertices in one and by lightmaps in the other, or by a different number of pages.
      if pages.len() != other_pages.len() {
        return Ok(None);
      }

      match pages.is_empty() {
        false => {
          for face in indices.as_chunks::<3>().0 {
            let corners: [usize; 3] = [face[0], face[1], face[2]].map(usize::from);

            for weights in Self::SAMPLES {
              let (Some(here), Some(there)) = (
                Self::sample(&pages, &vertices, corners, weights),
                Self::sample(&other_pages, &other_vertices, corners, weights),
              ) else {
                continue;
              };

              comparison.texels.add(Self::get_steps(&here, &there));
            }
          }
        }
        true => {
          for (vertex, other) in vertices.iter().zip(&other_vertices) {
            if let (Some(color), Some(other_color)) = (vertex.color, other.color) {
              let channels = |color: xray_level::LevelVertexColor, hemi: u8| {
                [color.r, color.g, color.b, color.sun, hemi].map(f32::from)
              };

              comparison.vertices.add(Self::get_steps(
                &channels(color, vertex.hemi),
                &channels(other_color, other.hemi),
              ));
            }
          }
        }
      }
    }

    Ok(Some(comparison))
  }

  /// Samples every channel of `pages` at the point of a face that `weights` give, filtered as in the game. Returns
  /// `None` when a corner has no lightmap coordinate.
  fn sample(
    pages: &[&RgbaImage],
    vertices: &[LevelVertex],
    corners: [usize; 3],
    weights: [f32; 3],
  ) -> Option<Vec<f32>> {
    let mut u: f32 = 0.0;
    let mut v: f32 = 0.0;

    for (corner, weight) in corners.into_iter().zip(weights) {
      let coordinate = vertices.get(corner)?.lightmap_coordinate?;

      u += coordinate.x * weight;
      v += coordinate.y * weight;
    }

    Some(pages.iter().flat_map(|page| Self::filter(page, u, v)).collect())
  }

  /// Samples `page` at `u`, `v` with bilinear filtering, clamped to the page.
  fn filter(page: &RgbaImage, u: f32, v: f32) -> [f32; 4] {
    let (width, height) = (page.width(), page.height());
    let x: f32 = (u * width as f32 - 0.5).clamp(0.0, (width - 1) as f32);
    let y: f32 = (v * height as f32 - 0.5).clamp(0.0, (height - 1) as f32);
    let (left, top) = (x.floor() as u32, y.floor() as u32);
    let (right, bottom) = ((left + 1).min(width - 1), (top + 1).min(height - 1));
    let (across, down) = (x - left as f32, y - top as f32);
    let texel = |x: u32, y: u32| page.get_pixel(x, y).0.map(f32::from);
    let (a, b, c, d) = (
      texel(left, top),
      texel(right, top),
      texel(left, bottom),
      texel(right, bottom),
    );

    std::array::from_fn(|channel| {
      let upper: f32 = a[channel] + (b[channel] - a[channel]) * across;
      let lower: f32 = c[channel] + (d[channel] - c[channel]) * across;

      upper + (lower - upper) * down
    })
  }

  /// Returns the largest channel difference between `here` and `there`, in whole steps of 255.
  fn get_steps(here: &[f32], there: &[f32]) -> u8 {
    here
      .iter()
      .zip(there)
      .map(|(here, there)| (here - there).abs().round() as u8)
      .max()
      .unwrap_or(0)
  }
}

/// Light difference between two compiles of a level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct LevelLightComparison {
  /// Difference at the sample points of lightmapped faces, over every channel of their pages.
  pub(super) texels: LightSpread,
  /// Difference at the vertices of vertex-lit faces, over colour, sun and sky.
  pub(super) vertices: LightSpread,
}

impl Display for LevelLightComparison {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    let spreads = [
      ("its lightmapped surfaces' light", &self.texels),
      ("its vertices' light", &self.vertices),
    ];
    let mut measured = spreads.iter().filter(|(_, spread)| spread.get_count() > 0).peekable();

    if measured.peek().is_none() {
      return write!(formatter, "no surface of its level carries light to measure");
    }

    for (index, (name, spread)) in measured.enumerate() {
      let separator: &str = if index == 0 { "" } else { "; " };

      write!(formatter, "{separator}{name} is {spread}")?;
    }

    Ok(())
  }
}

/// Visuals, shaders, render geometry and lightmap pages of a compiled level.
struct LitLevel {
  shaders: Vec<LevelShaderEntry>,
  visuals: Vec<LevelVisual>,
  geometry: LevelGeomSource<InMemoryChunkDataSource>,
  /// Pages by the name that shaders use, without the extension.
  pages: HashMap<String, RgbaImage>,
}

impl LitLevel {
  /// Reads the level whose files `read` returns by name; `None` without a `level` or `level.geom`.
  fn read(read: &impl Fn(&str) -> XrfResult<Option<Vec<u8>>>) -> XrfResult<Option<Self>> {
    let (Some(level), Some(geometry)) = (read(LevelLightComparer::LEVEL)?, read(LevelLightComparer::GEOMETRY)?) else {
      return Ok(None);
    };
    let shaders: Vec<LevelShaderEntry> = LevelFile::read_from_bytes(level.clone())?
      .shaders
      .map(|shaders| shaders.entries)
      .unwrap_or_default();
    let mut pages: HashMap<String, RgbaImage> = HashMap::default();

    for name in shaders.iter().flat_map(Self::get_page_names) {
      if !pages.contains_key(name)
        && let Some(bytes) = read(&format!("{name}.dds"))?
      {
        pages.insert(name.to_owned(), DdsFile::read_from_vec(bytes)?.decode_rgba(0)?);
      }
    }

    Ok(Some(Self {
      shaders,
      visuals: LevelFile::read_visuals_from_bytes(level)?
        .map(|visuals| visuals.visuals)
        .unwrap_or_default(),
      geometry: LevelGeomSource::open_from_bytes(geometry)?,
      pages,
    }))
  }

  /// Returns the lightmap pages that the visual's shader samples, in its order. Empty for a surface lit by its
  /// vertices, or with a shader the level does not list.
  ///
  /// # Errors
  ///
  /// Returns an error when the level lacks a page that the shader names.
  fn get_pages(&self, visual: &LevelVisual) -> XrfResult<Vec<&RgbaImage>> {
    let Some(shader) = self.shaders.get(usize::from(visual.header.shader_id)) else {
      return Ok(Vec::new());
    };

    Self::get_page_names(shader)
      .map(|name| {
        self
          .pages
          .get(name)
          .ok_or_else(|| XrfError::not_found(format!("lightmap {name}.dds, which a shader of the level names")))
      })
      .collect()
  }

  fn get_page_names(entry: &LevelShaderEntry) -> impl Iterator<Item = &str> {
    let textures: &[String] = match entry {
      LevelShaderEntry::Reference(reference) => &reference.textures,
      LevelShaderEntry::Empty | LevelShaderEntry::Malformed(_) => &[],
    };

    textures
      .iter()
      .map(String::as_str)
      .filter(|texture| texture.starts_with(LevelLightComparer::LIGHTMAP_PREFIX))
  }
}
