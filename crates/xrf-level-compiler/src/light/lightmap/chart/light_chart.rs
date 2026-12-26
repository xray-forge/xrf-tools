use xrf_collections::HashMap;
use xrf_math::{EPS_S, Vector2d, Vector3d};

use crate::light::lightmap::atlas::lightmap_placement::LightmapPlacement;
use crate::light::lightmap::chart::light_chart_scene::LightChartScene;
use crate::light::lightmap::chart::lightmap_orientation::LightmapOrientation;

/// Lightmap chart, xrLC's deflector (`CDeflector`, `xrLC_Light/xrDeflector.cpp`).
///
/// It holds faces of one material within the smoothing angle of one face, projected along their mean normal onto a
/// plane.
#[derive(Clone, Debug, PartialEq)]
pub struct LightChart {
  /// Mesh face indices, in the order they joined the chart (`UVpolys`).
  pub(crate) faces: Vec<u32>,
  /// Normal the chart is projected along.
  pub(crate) normal: Vector3d,
  /// Corners of each face projected onto the plane, in metres.
  pub(crate) projected: Vec<[Vector2d; 3]>,
  /// Width in texels without borders.
  pub(crate) width: u32,
  pub(crate) height: u32,
  /// Material of the faces (`GetBaseMaterial`).
  pub(crate) material: u16,
}

impl LightChart {
  /// Border of a chart in texels on each side, `BORDER`.
  pub(crate) const BORDER: u32 = 1;

  /// Side of a lightmap page in texels, `c_LMAP_size`.
  pub(crate) const PAGE_SIDE: u32 = 1024;

  /// Largest side of a chart in texels, `512 - 2 * BORDER` (`xrDeflector.cpp`).
  pub(crate) const MAXIMUM_SIDE: u32 = 512 - 2 * Self::BORDER;

  /// Weight of a face's area in the chart's normal, `EPS` (`OA_Export`).
  const AREA_WEIGHT: f32 = 0.000_01;

  /// Cuts one material split into charts, in cut order (`xrPhase_UVmap`), each sized by `Self::of`.
  ///
  /// Each chart starts from the largest uncharted face, the first of equals. It takes every face within the smoothing
  /// angle plus one degree of that normal (`CDeflector::OA_Place`), depth first through faces sharing a split vertex
  /// (`Face::OA_Unwarp`). Faces of no area start no chart.
  pub fn cut(split: &[u32], scene: &LightChartScene<'_>) -> Vec<Self> {
    let mut adjacency: HashMap<u32, Vec<u32>> = HashMap::new();

    for face in split {
      for vertex in scene.normals.faces[*face as usize] {
        adjacency.entry(vertex).or_default().push(*face);
      }
    }

    let limit: f32 = (scene.smooth_angle + 1.0).to_radians().cos();
    let mut is_charted: HashMap<u32, bool> = split.iter().map(|face| (*face, false)).collect();
    let mut charts: Vec<Self> = Vec::new();
    // A stable sort keeps the first of equals first.
    let mut seeds: Vec<u32> = split
      .iter()
      .copied()
      .filter(|face| scene.areas[*face as usize] > 0.0)
      .collect();

    seeds.sort_by(|first, second| scene.areas[*second as usize].total_cmp(&scene.areas[*first as usize]));

    for seed in seeds {
      if is_charted[&seed] {
        continue;
      }

      let normal: Vector3d = scene.face_normals[seed as usize].normalize();
      let accepts = |face: u32| normal.dot(&scene.face_normals[face as usize]) >= limit;
      let mut faces: Vec<u32> = Vec::new();
      // Each frame holds a charted face, and the corner and adjacent face to continue from.
      let mut stack: Vec<(u32, usize, usize)> = Vec::new();
      let mut visit = |face: u32, faces: &mut Vec<u32>, stack: &mut Vec<(u32, usize, usize)>| {
        let charted: &mut bool = is_charted.get_mut(&face).expect("a face of the split");

        if !*charted && accepts(face) {
          *charted = true;
          faces.push(face);
          stack.push((face, 0, 0));
        }
      };

      visit(seed, &mut faces, &mut stack);

      while let Some((face, corner, next)) = stack.last_mut() {
        if *corner == 3 {
          stack.pop();
          continue;
        }

        let vertex: u32 = scene.normals.faces[*face as usize][*corner];
        let adjacent: &[u32] = &adjacency[&vertex];

        if *next == adjacent.len() {
          *corner += 1;
          *next = 0;
          continue;
        }

        let neighbour: u32 = adjacent[*next];

        *next += 1;
        visit(neighbour, &mut faces, &mut stack);
      }

      // A seed with no finite normal is refused by its own test and starts no chart.
      if !faces.is_empty() {
        charts.push(Self::of(faces, scene));
      }
    }

    charts
  }

  /// Creates the chart of `faces` (`CDeflector::OA_Export`).
  ///
  /// The normal is the sum of the faces' normals, slightly weighted by area, and the plane is `build_camera`'s view
  /// along it. Each side in texels is the projected extent times the density and the faces' mean light density, plus a
  /// half, rounded up and clamped to 1..=[`Self::MAXIMUM_SIDE`].
  pub(crate) fn of(faces: Vec<u32>, scene: &LightChartScene<'_>) -> Self {
    let mut sum: Vector3d = Vector3d::ZERO;
    let mut density: f32 = 0.0;

    for face in &faces {
      let normal: &Vector3d = &scene.face_normals[*face as usize];
      let weight: f32 = 1.0 + Self::AREA_WEIGHT * scene.areas[*face as usize];
      let material: u16 = scene.mesh.faces[*face as usize].material;

      sum = Vector3d::new(
        sum.x + normal.x * weight,
        sum.y + normal.y * weight,
        sum.z + normal.z * weight,
      );
      density += scene.densities.get(usize::from(material)).copied().unwrap_or(0.0);
    }

    let length: f32 = (sum.x * sum.x + sum.y * sum.y + sum.z * sum.z).sqrt();
    let normal: Vector3d = if length > EPS_S && length.is_finite() {
      sum.normalize()
    } else {
      Vector3d::new(0.0, 1.0, 0.0)
    };

    density /= faces.len() as f32;

    let projected: Vec<[Vector2d; 3]> = Self::project(&faces, &normal, scene);
    let (minimum, maximum) = Self::get_rect(&projected);
    let side =
      |extent: f32| ((extent * scene.pixels_per_meter * density + 0.5).ceil() as u32).clamp(1, Self::MAXIMUM_SIDE);

    Self {
      material: faces
        .first()
        .map_or(0, |face| scene.mesh.faces[*face as usize].material),
      width: side(maximum.x - minimum.x),
      height: side(maximum.y - minimum.y),
      faces,
      normal,
      projected,
    }
  }

  /// Maps each face's corners into the texels `size` from `base` of a texture of `texture` texels
  /// (`CDeflector::RemapUV`).
  ///
  /// The result is in texture coordinates, a half texel in from each edge. A side with no extent becomes a tiny span
  /// around its middle.
  pub(crate) fn remap(
    &self,
    base: [u32; 2],
    size: [u32; 2],
    texture: [u32; 2],
    orientation: LightmapOrientation,
  ) -> Vec<[Vector2d; 3]> {
    let (minimum, maximum) = Self::get_rect(&self.projected);
    let extent: Vector2d = Vector2d::new(maximum.x - minimum.x, maximum.y - minimum.y);
    let span = |axis: usize| {
      let low: f32 = (base[axis] as f32 + 0.5) / texture[axis] as f32;
      let high: f32 = ((base[axis] + size[axis]) as f32 - 0.5) / texture[axis] as f32;

      if low >= high {
        let middle: f32 = low.midpoint(high);

        (middle - EPS_S, middle + EPS_S)
      } else {
        (low, high)
      }
    };
    let ((low_u, high_u), (low_v, high_v)) = (span(0), span(1));
    let (size_u, size_v) = (high_u - low_u, high_v - low_v);

    self
      .projected
      .iter()
      .map(|corners| {
        corners.map(|corner| match orientation {
          LightmapOrientation::Upright => Vector2d::new(
            ((corner.x - minimum.x) / extent.x) * size_u + low_u,
            ((corner.y - minimum.y) / extent.y) * size_v + low_v,
          ),
          LightmapOrientation::Crosswise => Vector2d::new(
            ((corner.y - minimum.y) / extent.y) * size_u + low_u,
            ((corner.x - minimum.x) / extent.x) * size_v + low_v,
          ),
        })
      })
      .collect()
  }

  /// Returns each face's lightmap coordinates at `placement`, inside the border (`CLightmap::Capture`).
  pub(crate) fn get_page_coordinates(&self, placement: &LightmapPlacement) -> Vec<[Vector2d; 3]> {
    let border: u32 = Self::BORDER;

    self.remap(
      [placement.x + border, placement.y + border],
      [placement.width - 2 * border, placement.height - 2 * border],
      [Self::PAGE_SIDE, Self::PAGE_SIDE],
      placement.orientation,
    )
  }

  /// Projects each face's corners into the view of `build_camera(normal, 0, up)` (`transform_tiny`).
  ///
  /// `up` is the world's up, or its x axis for a nearly vertical normal.
  fn project(faces: &[u32], normal: &Vector3d, scene: &LightChartScene<'_>) -> Vec<[Vector2d; 3]> {
    let world_up: Vector3d = if normal.y.abs() > 0.99 {
      Vector3d::new(1.0, 0.0, 0.0)
    } else {
      Vector3d::new(0.0, 1.0, 0.0)
    };
    let right: Vector3d = world_up.cross(normal).normalize_safe();
    let up: Vector3d = normal.cross(&right).normalize_safe();
    // `build_camera`, looking from the normal towards the origin.
    let view: Vector3d = Vector3d::new(-normal.x, -normal.y, -normal.z).normalize();
    let along: f32 = up.dot(&view);
    let view_up: Vector3d =
      Vector3d::new(view.x * -along + up.x, view.y * -along + up.y, view.z * -along + up.z).normalize();
    let view_right: Vector3d = view_up.cross(&view);
    let (shift_x, shift_y) = (-normal.dot(&view_right), -normal.dot(&view_up));

    faces
      .iter()
      .map(|face| {
        scene.mesh.faces[*face as usize]
          .get_corners(&scene.mesh.vertices)
          .map(|corner| {
            Vector2d::new(
              corner.x * view_right.x + corner.y * view_right.y + corner.z * view_right.z + shift_x,
              corner.x * view_up.x + corner.y * view_up.y + corner.z * view_up.z + shift_y,
            )
          })
      })
      .collect()
  }

  /// Returns the least and greatest projected coordinates (`CDeflector::GetRect`).
  fn get_rect(projected: &[[Vector2d; 3]]) -> (Vector2d, Vector2d) {
    let first: Vector2d = projected.first().map_or(Vector2d::new(0.0, 0.0), |corners| corners[0]);

    projected
      .iter()
      .flatten()
      .fold((first, first), |(minimum, maximum), corner| {
        (
          Vector2d::new(minimum.x.min(corner.x), minimum.y.min(corner.y)),
          Vector2d::new(maximum.x.max(corner.x), maximum.y.max(corner.y)),
        )
      })
  }
}
