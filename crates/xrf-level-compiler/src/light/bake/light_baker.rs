use std::collections::BTreeMap;
use std::time::Instant;

use xrf_dds::RgbaImage;
use xrf_error::XrfResult;
use xrf_fs::FileSource;
use xrf_geometry::BvhTracer;
use xrf_job::{JobHandle, parallel};
use xrf_level::{BuildCformFile, BuildCformRaycastFace, BuildPrjFile};

use crate::geometry::collision::geometry_ray_model::GeometryRayModel;
use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::split::geometry_cut::GeometryCut;
use crate::geometry::split::geometry_splits::GeometrySplits;
use crate::input::compiler_texture::CompilerTexture;
use crate::input::compiler_textures::CompilerTextures;
use crate::light::bake::light_backend::LightBackend;
use crate::light::bake::light_bake::LightBake;
use crate::light::bake::light_bake_input::LightBakeInput;
use crate::light::bake::light_bake_result::LightBakeResult;
use crate::light::bake::light_bake_stats::LightBakeStats;
use crate::light::bake::light_baked::LightBaked;
use crate::light::implicit::implicit_lighter::ImplicitLighter;
use crate::light::implicit::implicit_map::ImplicitMap;
use crate::light::lightmap::atlas::lightmap_atlas::LightmapAtlas;
use crate::light::lightmap::atlas::lightmap_images::LightmapImages;
use crate::light::lightmap::chart::light_chart_scene::LightChartScene;
use crate::light::lightmap::lit::light_chart_lighter::LightChartLighter;
use crate::light::lightmap::lit::lit_chart::LitChart;
use crate::light::point::light_color::LightColor;
use crate::light::source::light_sources::LightSources;
use crate::light::vertex::light_hemisphere::LightHemisphere;
use crate::light::vertex::light_model_faces::LightModelFaces;
use crate::light::vertex::light_models::LightModels;
use crate::light::vertex::light_models_input::LightModelsInput;
use crate::light::vertex::light_vertices::LightVertices;
use crate::ray::ray_scene::RayScene;
use crate::shadow::shadow_materials::ShadowMaterials;
use crate::shadow::shadow_materials_request::ShadowMaterialsRequest;

/// The light baker, the light step's part of a level's compile: the vertices ([`LightHemisphere`], [`LightVertices`]),
/// multi-use models and placements ([`LightModels`]) lit; the lightmapped faces cut into charts, lit and compressed
/// ([`LightChartLighter`]) and packed onto pages ([`LightmapAtlas`]); and each implicitly lit texture's map
/// ([`ImplicitLighter`]).
///
/// Every pass traces through a [`BvhTracer`], which finds every face a ray crosses. The lightmaps, the implicit maps
/// and the placements' vertices trace the level's ray model on the request's backend ([`LightBackend`]), which the GPU
/// mirrors byte for byte; the welded vertices' sky, the static vertices and the models' own light trace on the CPU.
/// Their light is matched to xrLC's in distribution, not vertex for vertex: where xrLC's tree loses a ray grazing a
/// face's edge, light leaks that this stops.
pub(crate) struct LightBaker;

impl LightBaker {
  /// The request's geometry lit, and its splits with each chart cut into a split of its own (`xrPhase_UVmap`).
  ///
  /// # Errors
  ///
  /// Returns an error when the shadow materials cannot be loaded, a multi-use model refuses its light, an implicitly
  /// lit texture's image is missing or unreadable, the job is cancelled, or the GPU backend cannot trace or fails.
  /// `Auto` falls back to the CPU where the GPU does not start.
  pub(crate) fn bake(request: &LightBakeInput<'_>) -> XrfResult<LightBaked> {
    let started: Instant = Instant::now();
    let LightBakeInput {
      level,
      tracing,
      mesh,
      normals,
      coordinates,
      shaders,
      ray_model,
      lights,
    } = *request;
    let project: &BuildPrjFile = level.project;
    // The bake runs within the geometry's compile, and its spans are the light step's.
    let job: JobHandle = level.job.recording_spans();
    let sources: LightSources = LightSources::from_file(lights);
    let load = |faces: &[BuildCformRaycastFace]| {
      ShadowMaterials::load(&ShadowMaterialsRequest {
        project,
        faces,
        library: level.library,
        textures: level.texture_files,
      })
    };
    let (hemispheres, (scene, GeometryCut { splits, charts })) = parallel::join(
      || -> XrfResult<Vec<f32>> {
        let welded: BuildCformFile = job.in_span("welded ray model", || {
          GeometryRayModel::build_welded(mesh, project, shaders)
        })?;

        job.in_span("hemispheres", || {
          Ok(LightHemisphere::of(
            mesh,
            &sources.hemi,
            &welded.build_tracer(),
            &load(&welded.raycast_faces)?,
          ))
        })
      },
      || {
        let scene: LightChartScene<'_> = job.in_span("chart scene", || {
          LightChartScene::of(
            mesh,
            normals,
            project,
            shaders,
            level.textures,
            level
              .quality
              .get_pixels_per_meter(project.params.lightmap_pixels_per_meter),
            level.quality.get_jitter_samples(project.params.lightmap_jitter_samples),
          )
        });
        let cut: GeometryCut = job.in_span("charts", || GeometrySplits::cut(mesh, shaders, Some(&scene)));

        (scene, cut)
      },
    );
    let hemispheres: Vec<f32> = hemispheres?;
    let shadows: ShadowMaterials = load(&ray_model.raycast_faces)?;

    job.check_cancelled()?;

    let tracer: BvhTracer = job.in_span("ray tree", || ray_model.build_tracer());
    let vertices: Vec<LightColor> = job.in_span("vertex light", || {
      LightVertices::of(mesh, normals, shaders, &hemispheres, &sources, &tracer, &shadows)
    });

    job.check_cancelled()?;

    let ray_faces: Vec<Option<u32>> = GeometryRayModel::get_static_faces(mesh, normals, shaders);
    let lighter: LightChartLighter<'_> = LightChartLighter {
      scene: &scene,
      lights: &sources,
      rays: RayScene {
        tracer: &tracer,
        shadows: &shadows,
      },
      ray_faces: &ray_faces,
      // `(4 + rms_zero) / 2` and `(8 + rms) / 2`.
      rms_zero: 4_u32.midpoint(project.params.lightmap_rms_zero),
      rms_shrink: 8_u32.midpoint(project.params.lightmap_rms),
    };
    let backend: LightBackend = job.in_span("backend start", || LightBackend::start(tracing, &lighter))?;
    let models: LightModels = job.in_span("model light", || -> XrfResult<LightModels> {
      let model_faces: LightModelFaces = LightModels::get_model_faces(project, shaders)?;

      LightModels::of_by(
        &LightModelsInput {
          project,
          shaders,
          lights: &sources,
          model_shadows: &load(&model_faces.faces)?,
          model_starts: &model_faces.starts,
          samples: level.quality.get_model_samples(&project.params),
        },
        |samples| backend.light_samples(&lighter, samples),
      )
    })?;

    job.check_cancelled()?;

    let lit: Vec<LitChart> = job.in_span("chart light", || backend.light_charts(&lighter, &charts, &job))?;
    // The atlas packs on one thread while the implicit maps mostly wait for the device.
    let ((atlas, lightmaps), implicit_maps) = parallel::join(
      || {
        let atlas: LightmapAtlas = job.in_span("atlas", || LightmapAtlas::pack(&charts, &lit, &scene));
        let lightmaps: LightmapImages = job.in_span("pages", || atlas.compose_all(&lit));

        drop(lit);

        (atlas, lightmaps)
      },
      || -> XrfResult<Vec<ImplicitMap>> {
        // xrLC lights no texture implicitly at draft quality (`ImplicitLighting`).
        if project.params.is_draft() {
          return Ok(Vec::new());
        }

        job.in_span("implicit maps", || {
          Self::get_implicit_maps(
            &backend,
            &ImplicitLighter {
              lighter: &lighter,
              coordinates: &coordinates.faces,
              job: &job,
            },
            mesh,
            project,
            level.textures,
            level.texture_files,
          )
        })
      },
    );
    let implicit_maps: Vec<ImplicitMap> = implicit_maps?;
    let stats: LightBakeStats = LightBakeStats {
      charts: charts.len(),
      lightmaps: atlas.pages,
      implicit_maps: implicit_maps.len(),
    };

    Ok(LightBaked {
      splits,
      light: LightBakeResult {
        vertices,
        models,
        faces: atlas.get_faces(&charts, mesh.faces.len()),
        lightmaps,
        implicit_maps,
        bake: LightBake {
          stats,
          traced_on: backend.get_traced_on().clone(),
          duration: started.elapsed(),
          phases: job.take_spans(),
        },
      },
    })
  }

  /// Each implicitly lit texture's map (`hasImplicitLighting`), over the faces of `mesh` rendered with it, its image
  /// read from `source`, the textures.
  ///
  /// # Errors
  ///
  /// Returns an error for a texture whose image is missing or unreadable, and when the GPU refuses a batch.
  fn get_implicit_maps(
    backend: &LightBackend,
    lighter: &ImplicitLighter<'_>,
    mesh: &GeometryMesh,
    project: &BuildPrjFile,
    textures: &[CompilerTexture],
    source: &dyn FileSource,
  ) -> XrfResult<Vec<ImplicitMap>> {
    let mut faces: BTreeMap<u16, Vec<u32>> = BTreeMap::new();

    for (index, face) in mesh.faces.iter().enumerate() {
      let Some(material) = project.materials.get(usize::from(face.material)) else {
        continue;
      };
      let is_rendered: bool = lighter
        .lighter
        .scene
        .is_rendered
        .get(usize::from(face.material))
        .copied()
        .unwrap_or(false);

      if is_rendered
        && textures
          .get(usize::from(material.texture))
          .is_some_and(|texture| texture.is_implicitly_lit)
      {
        faces.entry(material.texture).or_default().push(index as u32);
      }
    }

    faces
      .into_iter()
      .map(|(texture, faces)| {
        let texture: &CompilerTexture = &textures[usize::from(texture)];
        let image: RgbaImage = CompilerTextures::read_implicit_image(source, &texture.name)?;
        let (width, height) = image.dimensions();
        let base: Vec<[u8; 4]> = image.pixels().map(|pixel| pixel.0).collect();

        backend.light_implicit(lighter, texture.name.clone(), base, width, height, &faces)
      })
      .collect()
  }
}
