use std::ops::{ControlFlow, Range};

use xrf_geometry::TraceHit;
use xrf_job::parallel::join;
use xrf_level::LevelLightRole;
use xrf_math::glam::Vec3;

use crate::light::lightmap::chart::light_chart::LightChart;
use crate::light::lightmap::chart::light_chart_scene::LightChartScene;
use crate::light::lightmap::chart::light_texel_point::LightTexelPoint;
use crate::light::lightmap::lit::lightmap_layer::LightmapLayer;
use crate::light::lightmap::lit::lightmap_resampler::LightmapResampler;
use crate::light::lightmap::lit::lit_chart::LitChart;
use crate::light::lightmap::lit::lit_chart_next::LitChartNext;
use crate::light::point::light_color::LightColor;
use crate::light::point::light_occluders::LightOccluders;
use crate::light::point::light_point::LightPoint;
use crate::light::point::light_sample_point::LightSamplePoint;
use crate::light::source::light_sources::LightSources;
use crate::ray::ray_scene::RayScene;

/// What lights a level's charts, `CDeflector::Light` (`xrLC_Light/xrDeflectorLight.cpp`): the scene, its lights of
/// each role, the ray model they are traced through and what each of its faces lets through, and each mesh face's
/// index in it, which a texel's own face is skipped by.
pub(crate) struct LightChartLighter<'a> {
  pub(crate) scene: &'a LightChartScene<'a>,
  pub(crate) lights: &'a LightSources,
  /// The ray model the lights are traced through, on either backend.
  pub(crate) rays: RayScene<'a>,
  /// Each mesh face's index in the ray model ([`GeometryRayModel::get_static_faces`]).
  ///
  /// [`GeometryRayModel::get_static_faces`]: crate::geometry::collision::geometry_ray_model::GeometryRayModel::get_static_faces
  pub(crate) ray_faces: &'a [Option<u32>],
  /// The steps of 255 a chart may stray from its mean and be one colour, `(4 + rms_zero) / 2`.
  pub(crate) rms_zero: u32,
  /// The steps of 255 a chart may lose shrunk and grown again and be shrunk, `(8 + rms) / 2`.
  pub(crate) rms_shrink: u32,
}

impl LightChartLighter<'_> {
  /// The light and border `chart` takes, as `CDeflector::Light` leaves it: lit at its size ([`Self::calculate`]) and
  /// settled ([`Self::settle`]), lit again at a smaller size where it may shrink, then bordered ([`Self::expand`]).
  pub(crate) fn light(&self, chart: &LightChart) -> LitChart {
    match self.settle(self.calculate(chart, chart.width, chart.height)) {
      LitChartNext::Lit(lit) => lit,
      LitChartNext::Relit(width, height) => Self::expand(self.calculate(chart, width, height)),
      LitChartNext::Bordered(layer) => Self::expand(layer),
    }
  }

  /// What a chart's first `layer` leads to once filled ring by ring: one colour, two texels a side, where it may be
  /// ([`Self::get_one_colour`]); else lit again at a smaller size where it may shrink ([`Self::get_shrunk`]); else
  /// bordered as it is.
  pub(crate) fn settle(&self, mut layer: LightmapLayer) -> LitChartNext {
    layer.fill_borders(1);

    if let Some(color) = self.get_one_colour(&layer) {
      return LitChartNext::Lit(LitChart {
        width: 0,
        height: 0,
        layer: LightmapLayer::filled(2, 2, color),
      });
    }

    match self.get_shrunk(&layer) {
      Some((width, height)) => LitChartNext::Relit(width, height),
      None => LitChartNext::Bordered(layer),
    }
  }

  /// `CDeflector::L_Calculate`: `chart` lit at `width` by `height` texels ([`LightChartScene::get_points`]), its points lit on the
  /// CPU, each light first tested against the face that last stopped it on the chart.
  fn calculate(&self, chart: &LightChart, width: u32, height: u32) -> LightmapLayer {
    let points: Vec<LightTexelPoint> = self.scene.get_points(chart, width, height);
    let mut occluders: LightOccluders = LightOccluders::new(self.lights);
    let colors: Vec<LightColor> = points
      .iter()
      .map(|point| self.light_point(point.face, point.point, point.normal, &mut occluders))
      .collect();

    Self::assemble(width, height, &points, &colors)
  }

  /// The layer `width` by `height` of `points` lit `colors`: each texel the mean of its samples' light, an edge's texel
  /// its point's, halved, stored.
  pub(crate) fn assemble(width: u32, height: u32, points: &[LightTexelPoint], colors: &[LightColor]) -> LightmapLayer {
    let mut layer: LightmapLayer = LightmapLayer::new(width, height);

    Self::assemble_into(&mut layer, 0..(width * height) as usize, points, colors);

    layer
  }

  /// [`Self::assemble`] for the run `texels` of `layer`, which holds every texel of `points`, so a large map can be lit
  /// a band at a time.
  pub(crate) fn assemble_into(
    layer: &mut LightmapLayer,
    texels: Range<usize>,
    points: &[LightTexelPoint],
    colors: &[LightColor],
  ) {
    let mut sums: Vec<(LightColor, u32)> = vec![(LightColor::default(), 0); texels.len()];

    for (point, color) in points.iter().zip(colors) {
      let texel: usize = point.texel as usize;

      if point.is_edge {
        layer.surface[texel] = color.get_scaled(0.5).get_stored();
        layer.marker[texel] = LightmapLayer::LIT;
        continue;
      }

      let (sum, count) = &mut sums[texel - texels.start];

      *sum = LightColor {
        rgb: sum.rgb + color.rgb,
        hemi: sum.hemi + color.hemi,
        sun: sum.sun + color.sun,
      };
      *count += 1;
    }

    for (texel, (sum, count)) in texels.zip(&sums) {
      if *count > 0 {
        layer.surface[texel] = sum.get_scaled(1.0 / *count as f32).get_scaled(0.5).get_stored();
        layer.marker[texel] = LightmapLayer::LIT;
      }
    }
  }

  /// `LightPoint` at `point` facing `normal` from every light, `face`'s own triangle letting everything through, each
  /// light first tested against the face `occluders` remembers last stopping it whole.
  pub(crate) fn light_point(&self, face: u32, point: Vec3, normal: Vec3, occluders: &mut LightOccluders) -> LightColor {
    let skipped: Option<u32> = self.ray_faces.get(face as usize).copied().flatten();
    LightPoint::LEVEL.evaluate_remembering(
      &LightSamplePoint::new(point, normal),
      self.lights,
      &LevelLightRole::ALL,
      self.rays.tracer,
      |hit: &TraceHit| {
        if Some(hit.face) == skipped {
          0.0
        } else {
          self.rays.shadows.get_opacity(hit)
        }
      },
      occluders,
    )
  }

  /// `compress_Zero`: the lit texels' and first ring's mean, as stored, where every one of them lies within `rms_zero`
  /// steps of it, the hemisphere a third more; none where one strays or none is lit.
  fn get_one_colour(&self, layer: &LightmapLayer) -> Option<LightColor> {
    let near: Vec<&LightColor> = layer
      .surface
      .iter()
      .zip(&layer.marker)
      .filter(|(_, marker)| **marker >= 254)
      .map(|(color, _)| color)
      .collect();

    if near.is_empty() {
      return None;
    }

    let sum: LightColor = near.iter().fold(LightColor::default(), |sum, color| LightColor {
      rgb: sum.rgb + color.rgb,
      hemi: sum.hemi + color.hemi,
      sun: sum.sun + color.sun,
    });
    let mean: LightColor = sum.get_scaled(1.0 / near.len() as f32);
    let bytes =
      |color: &LightColor| [color.rgb.x, color.rgb.y, color.rgb.z, color.sun, color.hemi].map(LightColor::get_byte);
    let target: [u8; 5] = bytes(&mean);
    let limit: u32 = self.rms_zero;

    near
      .iter()
      .all(|color| {
        bytes(color)
          .iter()
          .zip(&target)
          .enumerate()
          .all(|(term, (byte, target))| {
            let apart: u32 = u32::from(byte.abs_diff(*target));

            if term == 4 {
              apart <= limit * 4 / 3
            } else {
              apart <= limit
            }
          })
      })
      .then(|| mean.get_stored())
  }

  /// `compress_RMS`: the smaller size the chart may be lit at, none where neither side may shrink. Each side of two
  /// texels or more tries half; where that holds a quarter, else three quarters; the other side as it is.
  fn get_shrunk(&self, layer: &LightmapLayer) -> Option<(u32, u32)> {
    let (width, height) = (layer.width, layer.height);
    let packed: Vec<[u8; 4]> = layer.get_packed();
    let (shrunk_width, shrunk_height) = join(
      || Self::get_shrunk_side(width, |width| self.holds(layer, &packed, width, height)),
      || Self::get_shrunk_side(height, |height| self.holds(layer, &packed, width, height)),
    );

    (shrunk_width.is_some() || shrunk_height.is_some())
      .then(|| (shrunk_width.unwrap_or(width), shrunk_height.unwrap_or(height)))
  }

  /// The least of a quarter, half and three quarters of `length` that `test` holds, a quarter tried only where half does.
  fn get_shrunk_side(length: u32, test: impl Fn(u32) -> bool) -> Option<u32> {
    if length < 2 {
      return None;
    }

    if test(length / 2) {
      Some(if test(length / 4) { length / 4 } else { length / 2 })
    } else {
      let three_quarters: u32 = length * 3 / 4;

      test(three_quarters).then_some(three_quarters)
    }
  }

  /// `rms_test`: whether `layer`, its texels `packed`, shrunk to `width` by `height` and grown back stays within
  /// `rms_shrink` steps on each of its lit and first two rings' texels. The hemisphere goes untested, as the source's
  /// hemisphere test reads the sun again.
  fn holds(&self, layer: &LightmapLayer, packed: &[[u8; 4]], width: u32, height: u32) -> bool {
    if width <= 1 || height <= 1 {
      return false;
    }

    let shrunk: Vec<[u8; 4]> = LightmapResampler::Lanczos3.resample(packed, layer.width, layer.height, width, height);
    let mut originals = layer
      .marker
      .chunks_exact(layer.width as usize)
      .zip(packed.chunks_exact(layer.width as usize));

    LightmapResampler::Cubic
      .try_for_each_row(&shrunk, width, height, layer.width, layer.height, |restored| {
        let is_held: bool = originals.next().is_none_or(|(markers, originals)| {
          markers
            .iter()
            .zip(originals.iter().zip(restored))
            .filter(|(marker, _)| **marker >= LightmapLayer::TAKEN)
            .all(|(_, (original, restored))| {
              original
                .iter()
                .zip(restored)
                .all(|(original, restored)| u32::from(original.abs_diff(*restored)) <= self.rms_shrink)
            })
        });

        if is_held {
          ControlFlow::Continue(())
        } else {
          ControlFlow::Break(())
        }
      })
      .is_continue()
  }

  /// The border round a lit `layer`: a side one texel across, a strip two texels wide of its texels, every one lit;
  /// any other, its lit and first-ring texels in a frame a texel wide, filled ring by ring.
  pub(crate) fn expand(layer: LightmapLayer) -> LitChart {
    let (width, height) = (layer.width, layer.height);
    let border: u32 = LightChart::BORDER;

    if width == 1 {
      let mut strip: LightmapLayer = LightmapLayer::new(2 * border, height + 2 * border);

      for y in 0..strip.height {
        let color: LightColor = layer.surface[(i64::from(y) - 1).clamp(0, i64::from(height) - 1) as usize];

        for x in 0..2 {
          let texel: usize = strip.get_index(x, y);

          strip.surface[texel] = color;
          strip.marker[texel] = LightmapLayer::LIT;
        }
      }

      return LitChart {
        width: 0,
        height,
        layer: strip,
      };
    }

    if height == 1 {
      let mut strip: LightmapLayer = LightmapLayer::new(width + 2 * border, 2 * border);

      for x in 0..strip.width {
        let color: LightColor = layer.surface[(i64::from(x) - 1).clamp(0, i64::from(width) - 1) as usize];

        for y in 0..2 {
          let texel: usize = strip.get_index(x, y);

          strip.surface[texel] = color;
          strip.marker[texel] = LightmapLayer::LIT;
        }
      }

      return LitChart {
        width,
        height: 0,
        layer: strip,
      };
    }

    let mut framed: LightmapLayer = LightmapLayer::new(width + 2 * border, height + 2 * border);

    for y in 0..height {
      for x in 0..width {
        let from: usize = layer.get_index(x, y);

        if layer.marker[from] >= 254 {
          let to: usize = framed.get_index(x + border, y + border);

          framed.surface[to] = layer.surface[from];
          framed.marker[to] = layer.marker[from];
        }
      }
    }

    framed.fill_borders(1);

    LitChart {
      width,
      height,
      layer: framed,
    }
  }
}
