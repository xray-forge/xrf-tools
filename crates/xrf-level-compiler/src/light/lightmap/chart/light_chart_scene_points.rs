use std::ops::Range;

use xrf_job::parallel::prelude::*;
use xrf_math::glam::Vec3;
use xrf_math::{Vector2d, Vector3d};

use crate::geometry::surface::geometry_normals::GeometryNormals;
use crate::light::lightmap::chart::light_chart::LightChart;
use crate::light::lightmap::chart::light_chart_scene::LightChartScene;
use crate::light::lightmap::chart::light_texel_point::LightTexelPoint;
use crate::light::lightmap::chart::lightmap_orientation::LightmapOrientation;

impl LightChartScene<'_> {
  /// The rows of a chart a thread makes the points of at a time, so a chart filling a page is not one thread's work.
  const BAND_ROWS: u32 = 32;

  /// The points `chart` is lit at, `width` by `height` texels, texel by texel then the edges' (`L_Calculate`). They
  /// depend on geometry alone, known before any light.
  ///
  /// A texel's points are its jitter samples on a face, the first of the chart's faces holding each, facing its
  /// corners' normals blended there and joined with the face's own (`L_Direct`). Each face's edges are then walked in
  /// eighth-texel steps, every texel with no sample and no walk yet taking the edge's point there, facing the face
  /// (`L_Direct_Edge`).
  pub fn get_points(&self, chart: &LightChart, width: u32, height: u32) -> Vec<LightTexelPoint> {
    let triangles: Vec<[Vector2d; 3]> =
      chart.remap([0, 0], [width, height], [width, height], LightmapOrientation::Upright);
    let mut points: Vec<LightTexelPoint> = (0..height)
      .step_by(Self::BAND_ROWS as usize)
      .collect::<Vec<u32>>()
      .into_par_iter()
      .map(|first| {
        let rows: Range<u32> = first..(first + Self::BAND_ROWS).min(height);

        self.get_samples(chart, &triangles, width, height, rows)
      })
      .collect::<Vec<_>>()
      .concat();
    let (dimension_x, dimension_y) = (width as f32, height as f32);
    let mut is_taken: Vec<bool> = vec![false; (width * height) as usize];

    for point in &points {
      is_taken[point.texel as usize] = true;
    }

    let texel_size: f32 = (1.0 / width.max(height) as f32) / 8.0;

    for (face, triangle) in chart.faces.iter().zip(&triangles) {
      let corners: [Vector3d; 3] = self.mesh.faces[*face as usize].get_corners(&self.mesh.vertices);

      for (first, second) in [(0, 1), (1, 2), (2, 0)] {
        let (start, end) = (triangle[first], triangle[second]);
        let (size_x, size_y) = (end.x - start.x, end.y - start.y);
        let steps: i64 = ((size_x.abs() / texel_size).ceil() as i64).max((size_y.abs() / texel_size).ceil() as i64);

        if steps <= 0 {
          continue;
        }

        let (from, to) = (corners[first], corners[second]);
        let along: Vector3d = Vector3d::new(to.x - from.x, to.y - from.y, to.z - from.z);

        for step in 0..=steps {
          let time: f32 = step as f32 / steps as f32;
          let x: i64 = ((size_x * time + start.x) * dimension_x).floor() as i64;
          let y: i64 = ((size_y * time + start.y) * dimension_y).floor() as i64;

          if !(0..i64::from(width)).contains(&x) || !(0..i64::from(height)).contains(&y) {
            continue;
          }

          let texel: usize = (y as u32 * width + x as u32) as usize;

          if is_taken[texel] {
            continue;
          }

          let normal: &Vector3d = &self.face_normals[*face as usize];

          is_taken[texel] = true;
          points.push(LightTexelPoint {
            texel: texel as u32,
            face: *face,
            point: Vec3::new(
              from.x + along.x * time,
              from.y + along.y * time,
              from.z + along.z * time,
            ),
            normal: Vec3::from(normal),
            is_edge: true,
          });
        }
      }
    }

    points
  }

  /// The points of `rows`' texels of `chart` at `width` by `height`, its faces at `triangles` on it: each texel's
  /// jitter samples, on the first face holding each. A texel's samples depend on no other row's.
  fn get_samples(
    &self,
    chart: &LightChart,
    triangles: &[[Vector2d; 3]],
    width: u32,
    height: u32,
    rows: Range<u32>,
  ) -> Vec<LightTexelPoint> {
    let jitter: &[[f32; 2]] = self.get_jitter();
    let (dimension_x, dimension_y) = (width as f32, height as f32);
    let (half_x, half_y) = (0.5 / dimension_x, 0.5 / dimension_y);
    let (spread_x, spread_y) = (0.4999 / dimension_x, 0.4999 / dimension_y);
    let first_texel: u32 = rows.start * width;
    // Each texel's samples: the chart's face holding each, and where on it.
    let mut held: Vec<Option<(usize, [f32; 3])>> = vec![None; rows.len() * width as usize * jitter.len()];

    for (index, triangle) in triangles.iter().enumerate() {
      let (xs, ys) = Self::get_texels(triangle, width, height);

      for y in ys.start.max(rows.start)..ys.end.min(rows.end) {
        for x in xs.clone() {
          let slot: usize = (y * width + x - first_texel) as usize * jitter.len();

          for (held, [jitter_x, jitter_y]) in held[slot..slot + jitter.len()].iter_mut().zip(jitter) {
            if held.is_none() {
              let sample: Vector2d = Vector2d::new(
                x as f32 / dimension_x + half_x + jitter_x * spread_x,
                y as f32 / dimension_y + half_y + jitter_y * spread_y,
              );

              *held = Self::get_barycentric(triangle, &sample).map(|weights| (index, weights));
            }
          }
        }
      }
    }

    held
      .chunks_exact(jitter.len())
      .zip(first_texel..)
      .flat_map(|(samples, texel)| samples.iter().flatten().map(move |sample| (texel, sample)))
      .map(|(texel, (index, weights))| self.get_sample(texel, chart.faces[*index], weights))
      .collect()
  }

  /// The sample of `texel` at `weights` on `face`: its corners blended there, facing its corners' normals blended there
  /// and joined with its own normal (`exact_normalize` each time).
  fn get_sample(&self, texel: u32, face: u32, weights: &[f32; 3]) -> LightTexelPoint {
    let normals: &GeometryNormals = self.normals;
    let splits: [u32; 3] = normals.faces[face as usize];
    let point: Vector3d = Self::blend(splits.map(|split| normals.positions[split as usize]), weights);
    let blended: Vector3d = Self::blend(splits.map(|split| normals.normals[split as usize]), weights).exact_normalize();
    let own: &Vector3d = &self.face_normals[face as usize];
    let normal: Vector3d = Vector3d::new(blended.x + own.x, blended.y + own.y, blended.z + own.z).exact_normalize();

    LightTexelPoint {
      texel,
      face,
      point: Vec3::from(point),
      normal: Vec3::from(normal),
      is_edge: false,
    }
  }

  /// `values` at a face's corners blended by `weights` on them.
  pub(crate) fn blend(values: [Vector3d; 3], weights: &[f32; 3]) -> Vector3d {
    Vector3d::new(
      values[0].x * weights[0] + values[1].x * weights[1] + values[2].x * weights[2],
      values[0].y * weights[0] + values[1].y * weights[1] + values[2].y * weights[2],
      values[0].z * weights[0] + values[1].z * weights[1] + values[2].z * weights[2],
    )
  }

  /// The texels whose samples may fall on `triangle`, over a layer `width` by `height`.
  fn get_texels(triangle: &[Vector2d; 3], width: u32, height: u32) -> (Range<u32>, Range<u32>) {
    let range = |values: [f32; 3], side: u32| {
      let low: f32 = values.into_iter().fold(f32::INFINITY, f32::min);
      let high: f32 = values.into_iter().fold(f32::NEG_INFINITY, f32::max);
      let first: i64 = ((low * side as f32).floor() as i64 - 1).max(0);
      let last: i64 = ((high * side as f32).ceil() as i64 + 1).min(i64::from(side) - 1);

      first as u32..(last + 1).max(first) as u32
    };

    (
      range(triangle.map(|corner| corner.x), width),
      range(triangle.map(|corner| corner.y), height),
    )
  }

  /// `_TCF::barycentric`: `point`'s weights on `triangle`'s corners, where each lies between 0 and 1 (`isInside`).
  pub(crate) fn get_barycentric(triangle: &[Vector2d; 3], point: &Vector2d) -> Option<[f32; 3]> {
    let [first, second, third] = triangle;
    let (v02_x, v02_y) = (first.x - third.x, first.y - third.y);
    let (v12_x, v12_y) = (second.x - third.x, second.y - third.y);
    let (pv2_x, pv2_y) = (point.x - third.x, point.y - third.y);
    let m00: f32 = v02_x * v02_x + v02_y * v02_y;
    let m01: f32 = v02_x * v12_x + v02_y * v12_y;
    let m11: f32 = v12_x * v12_x + v12_y * v12_y;
    let r0: f32 = v02_x * pv2_x + v02_y * pv2_y;
    let r1: f32 = v12_x * pv2_x + v12_y * pv2_y;
    let determinant: f32 = m00 * m11 - m01 * m01;
    let u: f32 = (m11 * r0 - m01 * r1) / determinant;
    let v: f32 = (m00 * r1 - m01 * r0) / determinant;
    let w: f32 = 1.0 - u - v;

    [u, v, w]
      .iter()
      .all(|weight| (0.0..=1.0).contains(weight))
      .then_some([u, v, w])
  }
}
