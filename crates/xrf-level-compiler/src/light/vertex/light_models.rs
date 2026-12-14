use std::f32::consts::{PI, TAU};
use std::ops::Range;

use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_geometry::{BvhTracer, PointWelder, TraceHit, Tracer, Triangle};
use xrf_job::parallel::prelude::*;
use xrf_level::{BuildCformRaycastFace, BuildPrjFile, BuildPrjMuModel, BuildPrjMuReference, LevelLightRole};
use xrf_math::glam::Vec3;
use xrf_math::{Matrix4x4, Vector3d};

use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::model::geometry_placement::GeometryPlacement;
use crate::geometry::surface::geometry_normals::GeometryNormals;
use crate::input::compiler_shaders::CompilerShaders;
use crate::light::point::light_color::LightColor;
use crate::light::point::light_point::LightPoint;
use crate::light::point::light_sample_point::LightSamplePoint;
use crate::light::source::light_sources::LightSources;
use crate::light::vertex::light_line::LightLine;
use crate::light::vertex::light_mean::LightMean;
use crate::light::vertex::light_model_faces::LightModelFaces;
use crate::light::vertex::light_models_input::LightModelsInput;
use crate::light::vertex::light_reference::LightReference;
use crate::light::vertex::light_tree_color::LightTreeColor;
use crate::shadow::shadow_materials::ShadowMaterials;

/// One multi-use model's vertices, as its own normals pass splits them, with what lighting them needs.
struct LitModel {
  positions: Vec<Vector3d>,
  normals: Vec<Vector3d>,
  /// Each vertex's faces' mean `vert_ambient` and `vert_translucency`.
  ambient: Vec<f32>,
  translucency: Vec<f32>,
  /// Each vertex's group of vertices within `EPS_L` of the first at its place.
  groups: Vec<u32>,
}

/// One lighting of a model's vertices ([`LightModels::get_samples`], [`LightModels::finish`]): placed by `transform`,
/// from `samples` jittered samples each, seeded by `seed`.
struct LightPass<'a> {
  model: &'a LitModel,
  transform: &'a Matrix4x4,
  samples: u32,
  seed: u64,
}

/// The multi-use models' light as xrLC computes it (`xrLC/xrMU_Model_Calc_lighting.cpp`).
///
/// - **A model**'s vertices are lit in its own space by the sky alone, through a ray model of its own shadow-casting
///   faces (`xrMU_Model::calc_lighting`): the sky term its trees store in each vertex.
/// - **A placement**'s vertices are lit with every term through the level's ray model
///   (`xrMU_Reference::calc_lighting`). Its tree's scale and bias for each term are a least-squares line of the
///   placement's term on the model's sky term (`vfComputeLinearRegression`), then `simple_optimize` on the model's
///   sun, which is 0, so only the bias moves toward the term's mean.
///
/// A vertex is lit from [`Self::SAMPLES`] samples ([`Self::DRAFT_SAMPLES`] at draft), each from a normal jittered
/// within `Self::JITTER_DEGREES` and a step along it, its faces' mean `vert_ambient` added to the sky. Vertices within
/// `EPS_L` of the first at a place then move toward their brightest by their mean `vert_translucency`, never darker,
/// and are halved. Where xrLC jitters from its global random source, this seeds by model, placement, vertex and
/// sample, so a compile is repeatable.
///
/// A model's own faces are traced through a [`BvhTracer`] of them, every face a ray crosses found. The placements'
/// samples are lit together, about `Self::CHUNK_SAMPLES` at a time, by whatever traces the level's ray model: the
/// light step's GPU in a compile.
#[derive(Clone, Debug, PartialEq)]
pub struct LightModels {
  /// Each model's vertices' light, by model in `build.prj`'s order and vertex as its normals pass splits them.
  pub models: Vec<Vec<LightColor>>,
  /// Each placement's, in `build.prj`'s order.
  pub references: Vec<LightReference>,
}

impl LightModels {
  /// Samples a vertex above draft quality.
  pub const SAMPLES: u32 = 6;

  /// Samples a vertex at draft quality.
  pub const DRAFT_SAMPLES: u32 = 1;

  /// The cone a sample's normal is jittered within.
  pub const JITTER_DEGREES: f32 = 30.0;

  /// How far along its normal the last sample steps, the first not at all.
  const SAMPLE_REACH: f32 = 0.2;

  /// The placements' samples lit together at most, unless one placement holds more: as many as the GPU lights charts
  /// in at a time.
  const CHUNK_SAMPLES: usize = 1 << 21;

  /// The faces each model lights itself through, in model space and their models' order, as records for
  /// `ShadowMaterials::load`, with where each model's start.
  ///
  /// # Errors
  ///
  /// Returns an error for a model face naming a vertex the model lacks or a material of no compiler shader.
  pub fn get_model_faces(project: &BuildPrjFile, shaders: &CompilerShaders) -> XrfResult<LightModelFaces> {
    let mut faces: Vec<BuildCformRaycastFace> = Vec::new();
    let mut starts: Vec<usize> = Vec::with_capacity(project.mu_models.len());

    for model in &project.mu_models {
      starts.push(faces.len());

      for (number, face) in model.faces.iter().enumerate() {
        if shaders.require(model, number, face)?.casts_shadow() {
          faces.push(BuildCformRaycastFace {
            material: face.material,
            material_padding: 0,
            game_material: face.game_material,
            texture_coordinates: face.texture_coordinates,
            reserved: 0,
            trailing_padding: 0,
          });
        }
      }
    }

    Ok(LightModelFaces { faces, starts })
  }

  /// The light of the input's project's models and placements: the models through their own faces, the placements
  /// through the level's ray model in `tracer`, each face dimming a ray as `shadows` says, on the CPU.
  ///
  /// # Errors
  ///
  /// Returns an error where a model cannot be loaded or a placement names a model the project lacks.
  pub fn of(input: &LightModelsInput<'_>, tracer: &(impl Tracer + Sync), shadows: &ShadowMaterials) -> XrfResult<Self> {
    Self::of_by(input, |samples| {
      Ok(
        LightPoint::LEVEL.light_all(samples, input.lights, &LevelLightRole::ALL, tracer, |hit| {
          shadows.get_opacity(hit)
        }),
      )
    })
  }

  /// [`Self::of`], the placements' samples lit by `light_placements`, each sample's light from every light of the
  /// input's in their order.
  ///
  /// # Errors
  ///
  /// Returns an error where a model cannot be loaded, a placement names a model the project lacks, or
  /// `light_placements` fails.
  pub(crate) fn of_by(
    input: &LightModelsInput<'_>,
    light_placements: impl FnMut(&[LightSamplePoint]) -> XrfResult<Vec<LightColor>>,
  ) -> XrfResult<Self> {
    let lit_models: Vec<LitModel> = input
      .project
      .mu_models
      .iter()
      .map(|model| Self::prepare(model, input.shaders))
      .collect::<XrfResult<_>>()?;
    let models: Vec<Vec<LightColor>> = Self::light_own(input, &lit_models);
    let references: Vec<LightReference> = Self::light_references(input, &lit_models, &models, light_placements)?;

    Ok(Self { models, references })
  }

  /// Each model's vertices lit in its own space by the sky alone, through its own shadow-casting faces.
  fn light_own(input: &LightModelsInput<'_>, lit_models: &[LitModel]) -> Vec<Vec<LightColor>> {
    let sky: LightSources = LightSources::only_sky(&input.lights.hemi);

    input
      .project
      .mu_models
      .par_iter()
      .zip(lit_models)
      .enumerate()
      .map(|(index, (model, lit))| {
        let own: BvhTracer = Self::get_model_tracer(model, input.shaders);
        let start: u32 = input.model_starts[index] as u32;
        let pass: LightPass<'_> = LightPass {
          model: lit,
          transform: &Matrix4x4::IDENTITY,
          samples: input.samples,
          seed: (index as u64) << 32,
        };
        let points: Vec<LightSamplePoint> = Self::get_samples(&pass);
        let lit_points: Vec<LightColor> =
          LightPoint::LEVEL.light_all(&points, &sky, &[LevelLightRole::Hemi], &own, |hit| {
            input.model_shadows.get_opacity(&TraceHit {
              face: hit.face + start,
              ..*hit
            })
          });

        Self::finish(&pass, &lit_points)
      })
      .collect()
  }

  /// Each placement's vertices lit by `light_placements`, a chunk of placements' samples at a time, and fitted to its
  /// model's light of `models`.
  fn light_references(
    input: &LightModelsInput<'_>,
    lit_models: &[LitModel],
    models: &[Vec<LightColor>],
    mut light_placements: impl FnMut(&[LightSamplePoint]) -> XrfResult<Vec<LightColor>>,
  ) -> XrfResult<Vec<LightReference>> {
    let placements: &[BuildPrjMuReference] = &input.project.mu_references;
    let mut references: Vec<LightReference> = Vec::with_capacity(placements.len());

    while references.len() < placements.len() {
      let mut passes: Vec<(usize, LightPass<'_>)> = Vec::new();
      let mut count: usize = 0;

      for (index, reference) in placements.iter().enumerate().skip(references.len()) {
        if !passes.is_empty() && count >= Self::CHUNK_SAMPLES {
          break;
        }

        GeometryPlacement::get_model(input.project, index, reference)?;

        let model: &LitModel = &lit_models[reference.model as usize];

        count += model.positions.len() * input.samples as usize;
        passes.push((
          reference.model as usize,
          LightPass {
            model,
            transform: &reference.transform,
            samples: input.samples,
            seed: (1 << 63) | ((index as u64) << 32),
          },
        ));
      }

      let points: Vec<Vec<LightSamplePoint>> = passes.par_iter().map(|(_, pass)| Self::get_samples(pass)).collect();
      let lit_points: Vec<LightColor> = light_placements(&points.concat())?;
      let ranges: Vec<Range<usize>> = points
        .iter()
        .scan(0, |start, points| {
          let range: Range<usize> = *start..*start + points.len();

          *start = range.end;
          Some(range)
        })
        .collect();
      let fitted: Vec<LightReference> = passes
        .par_iter()
        .zip(ranges)
        .map(|((model, pass), range)| Self::fit(&models[*model], Self::finish(pass, &lit_points[range])))
        .collect();

      references.extend(fitted);
    }

    Ok(references)
  }

  /// A model's vertices split by its own normals pass, and each one's ambient, translucency and group.
  fn prepare(model: &BuildPrjMuModel, shaders: &CompilerShaders) -> XrfResult<LitModel> {
    let mesh: GeometryMesh = GeometryMesh::of_model(model)?;
    let normals: GeometryNormals = GeometryNormals::of(&mesh);
    let count: usize = normals.positions.len();
    let mut ambients: Vec<LightMean> = vec![LightMean::default(); count];
    let mut translucencies: Vec<LightMean> = vec![LightMean::default(); count];

    for (face, corners) in mesh.faces.iter().zip(&normals.faces) {
      let (ambient, translucency): (f32, f32) = shaders
        .get(face.material)
        .map_or((0.0, 0.0), |shader| (shader.vertex_ambient, shader.vertex_translucency));

      for corner in corners {
        ambients[*corner as usize].add(ambient);
        translucencies[*corner as usize].add(translucency);
      }
    }

    let mut welder: PointWelder = PointWelder::default();
    let groups: Vec<u32> = normals.positions.iter().map(|position| welder.weld(position)).collect();

    Ok(LitModel {
      ambient: ambients.iter().map(LightMean::get).collect(),
      translucency: translucencies.iter().map(LightMean::get).collect(),
      positions: normals.positions,
      normals: normals.normals,
      groups,
    })
  }

  /// The ray model a model lights itself through: its shadow-casting faces in its own space, every one kept
  /// (`export_cform_rcast` with no transform).
  fn get_model_tracer(model: &BuildPrjMuModel, shaders: &CompilerShaders) -> BvhTracer {
    let corner = |index: u32| {
      let vertex: &Vector3d = &model.vertices[index as usize];

      Vec3::from(vertex)
    };
    let triangles: Vec<Triangle> = model
      .faces
      .iter()
      .enumerate()
      .filter(|(number, face)| {
        shaders
          .require(model, *number, face)
          .is_ok_and(|shader| shader.casts_shadow())
      })
      .map(|(_, face)| Triangle::new(face.vertices.map(corner)))
      .collect();

    BvhTracer::of_triangles(triangles)
  }

  /// `xrMU_Model::calc_lighting`'s samples: each vertex of the pass's model placed as the pass says, then its samples
  /// in turn, each from a jittered normal and a step along it; vertex after vertex.
  fn get_samples(pass: &LightPass<'_>) -> Vec<LightSamplePoint> {
    let LightPass {
      model,
      transform,
      samples,
      seed,
    } = *pass;

    (0..model.positions.len())
      .into_par_iter()
      .flat_map_iter(|vertex| {
        let place: Vector3d = GeometryPlacement::transform(transform, &model.positions[vertex]);
        let turned: Vector3d = Self::rotate(transform, &model.normals[vertex]);
        let axis: Vec3 = Vec3::from(turned.exact_normalize());

        (0..samples).map(move |sample| {
          let reach: f32 = Self::SAMPLE_REACH * sample as f32 / samples as f32;
          let jittered: Vec3 = Self::jitter(axis, seed | ((vertex as u64) << 8) | u64::from(sample));

          LightSamplePoint::new(Vec3::from(place) + jittered * reach, jittered)
        })
      })
      .collect()
  }

  /// `xrMU_Model::calc_lighting`'s finish: each vertex's light the mean of its samples' `lit`, in
  /// [`Self::get_samples`]'s order, the sky with its ambient; then the translucency pass and the halving.
  fn finish(pass: &LightPass<'_>, lit: &[LightColor]) -> Vec<LightColor> {
    let LightPass { model, samples, .. } = *pass;
    let colors: Vec<LightColor> = lit
      .par_chunks(samples as usize)
      .enumerate()
      .map(|(vertex, lit)| {
        let mut sum: LightColor = LightColor::default();

        for sample in lit {
          sum = LightColor {
            rgb: sum.rgb + sample.rgb,
            hemi: sum.hemi + sample.hemi,
            sun: sum.sun + sample.sun,
          };
        }

        let mut color: LightColor = sum.get_scaled(1.0 / samples as f32);

        color.hemi += model.ambient[vertex];
        color.get_stored()
      })
      .collect();
    let mut brightest: HashMap<u32, LightColor> = HashMap::new();

    for (color, group) in colors.iter().zip(&model.groups) {
      let entry: &mut LightColor = brightest.entry(*group).or_default();

      *entry = LightColor {
        rgb: entry.rgb.max(color.rgb),
        hemi: entry.hemi.max(color.hemi),
        sun: entry.sun.max(color.sun),
      };
    }

    colors
      .iter()
      .zip(&model.groups)
      .zip(&model.translucency)
      .map(|((color, group), translucency)| {
        let level: f32 = LightColor::get_fixed(*translucency);
        let other: &LightColor = &brightest[group];
        let unlevel: f32 = 1.0 - level;

        LightColor {
          rgb: color.rgb.lerp(other.rgb, level).max(color.rgb),
          hemi: (unlevel * color.hemi + level * other.hemi).max(color.hemi),
          sun: (unlevel * color.sun + level * other.sun).max(color.sun),
        }
        .get_scaled(0.5)
        .get_stored()
      })
      .collect()
  }

  /// A normal turned by `transform`'s rotation, its translation dropped (the inverse transpose of the rotation by
  /// `transform_dir`; the rotation of a placement is orthonormal, so the transform's own 3 by 3 part).
  fn rotate(transform: &Matrix4x4, normal: &Vector3d) -> Vector3d {
    let m: &[f32; Matrix4x4::ELEMENTS] = &transform.values;

    Vector3d::new(
      normal.x * m[0] + normal.y * m[4] + normal.z * m[8],
      normal.x * m[1] + normal.y * m[5] + normal.z * m[9],
      normal.x * m[2] + normal.y * m[6] + normal.z * m[10],
    )
  }

  /// A direction within [`Self::JITTER_DEGREES`] of `axis`, uniform over the cone, from `seed`.
  fn jitter(axis: Vec3, seed: u64) -> Vec3 {
    let mut state: u64 = seed;
    let mut next = || {
      // SplitMix64.
      state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);

      let mut value: u64 = state;

      value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
      value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
      ((value ^ (value >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    };
    let cosine: f32 = 1.0 - next() * (1.0 - (Self::JITTER_DEGREES * PI / 180.0).cos());
    let sine: f32 = (1.0 - cosine * cosine).max(0.0).sqrt();
    let turn: f32 = next() * TAU;
    let (side, up) = axis.any_orthonormal_pair();

    (axis * cosine + side * (sine * turn.cos()) + up * (sine * turn.sin())).normalize()
  }

  /// `xrMU_Reference::calc_lighting`'s fit: the placement lit `colors`, its tree's scale and bias for each of red,
  /// green, blue, sky and sun the placement's term on the model's sky term.
  fn fit(model: &[LightColor], colors: Vec<LightColor>) -> LightReference {
    let terms = |color: &LightColor| [color.rgb.x, color.rgb.y, color.rgb.z, color.hemi, color.sun];
    let sky: Vec<f64> = model.iter().map(|color| f64::from(color.hemi)).collect();
    let model_sun: Vec<f64> = model.iter().map(|color| f64::from(color.sun)).collect();
    let mut scale: [f32; 5] = [1.0, 1.0, 1.0, 1.0, 1.0];
    let mut bias: [f32; 5] = [0.0; 5];

    for term in 0..5 {
      let values: Vec<f64> = colors.iter().map(|color| f64::from(terms(color)[term])).collect();

      let line: LightLine = Self::optimize(&model_sun, &values, Self::regress(&sky, &values));

      (scale[term], bias[term]) = (line.scale, line.bias);
    }

    let color = |[red, green, blue, hemi, sun]: [f32; 5]| LightTreeColor {
      rgb: Vec3::new(red, green, blue),
      hemi,
      sun,
    };

    LightReference {
      colors,
      scale: color(scale),
      bias: color(bias),
    }
  }

  /// `vfComputeLinearRegression`: the least-squares line `b = a * scale + bias`, in double precision.
  pub fn regress(a: &[f64], b: &[f64]) -> LightLine {
    let count: f64 = a.len() as f64;
    let sum_a: f64 = a.iter().sum();
    let sum_b: f64 = b.iter().sum();
    let sum_ab: f64 = a.iter().zip(b).map(|(a, b)| a * b).sum();
    let sum_aa: f64 = a.iter().map(|a| a * a).sum();
    let denominator: f64 = count * sum_aa - sum_a * sum_a;
    let scale: f32 = if denominator.abs() > f64::from(xrf_math::EPS_S) {
      ((count * sum_ab - sum_a * sum_b) / denominator) as f32
    } else {
      0.0
    };
    let bias: f32 = if a.is_empty() {
      0.0
    } else {
      ((sum_b - f64::from(scale) * sum_a) / count) as f32
    };

    LightLine { scale, bias }
  }

  /// `simple_optimize`: the line moved a seventh at a time toward the mean of `b` over `a`, while its mean error falls.
  pub fn optimize(a: &[f64], b: &[f64], start: LightLine) -> LightLine {
    let count: f64 = a.len() as f64;
    let (mut scale, mut bias): (f64, f64) = (f64::from(start.scale), f64::from(start.bias));
    let mut error: f64 = f64::from(f32::MAX);

    for _ in 0..128 {
      let (old_scale, old_bias): (f64, f64) = (scale, bias);
      let near: Vec<(f64, f64)> = a
        .iter()
        .zip(b)
        .filter(|(a, _)| a.abs() > f64::from(xrf_math::EPS_L))
        .map(|(a, b)| (*a, *b))
        .collect();
      let new_scale: f64 = if near.is_empty() {
        scale
      } else {
        near.iter().map(|(a, b)| (b - bias) / a).sum::<f64>() / near.len() as f64
      };
      let new_bias: f64 = if scale.abs() > f64::from(xrf_math::EPS) {
        a.iter().zip(b).map(|(a, b)| b - a / scale).sum::<f64>() / count
      } else {
        bias
      };

      scale = (6.0 * scale + new_scale) / 7.0;
      bias = (6.0 * bias + new_bias) / 7.0;

      let mean_error: f64 = a.iter().zip(b).map(|(a, b)| b - (a * scale + bias)).sum::<f64>() / count;

      if mean_error < error {
        error = mean_error;

        if error < f64::from(xrf_math::EPS) {
          return LightLine {
            scale: scale as f32,
            bias: bias as f32,
          };
        }
      } else {
        return LightLine {
          scale: old_scale as f32,
          bias: old_bias as f32,
        };
      }
    }

    LightLine {
      scale: scale as f32,
      bias: bias as f32,
    }
  }
}
