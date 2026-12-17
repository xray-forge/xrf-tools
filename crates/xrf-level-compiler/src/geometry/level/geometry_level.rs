use std::collections::BTreeSet;

use xrf_collections::HashMap;
use xrf_dds::RgbaImage;
use xrf_error::{XrfError, XrfResult};
use xrf_geometry::ProgressiveWindow;
use xrf_job::{JobHandle, JobScope};
use xrf_level::{
  BuildCformFile, BuildPrjFile, LevelCformFile, LevelCformGeometry, LevelCformHeader, LevelGeomBuffers,
  LevelGeomPacker, LevelGeomSlideWindowItem, LevelGlow, LevelHeaderChunk, LevelLightsFile, LevelPortal, LevelRecord,
  LevelSector, LevelShaderEntry, LevelShadersChunk, LevelVisualRecord,
};
use xrf_math::Sphere;
use xrf_ogf::{
  OgfFastpathChunk, OgfGeometryContainerChunk, OgfHeaderChunk, OgfLodDefinitionChunk, OgfLodFacet, OgfLodVertex,
  OgfModelType, OgfSlideWindow, OgfSwiContainerChunk, OgfSwiDataChunk, OgfTreeColor, OgfTreeDefinitionChunk,
};

use crate::compile::level_compile_phase::LevelCompilePhase;
use crate::compile::level_compile_phases::LevelCompilePhases;
use crate::geometry::collision::geometry_collision::GeometryCollision;
use crate::geometry::collision::geometry_ray_model::GeometryRayModel;
use crate::geometry::hierarchy::geometry_bounds::GeometryBounds;
use crate::geometry::hierarchy::geometry_hierarchy::GeometryHierarchy;
use crate::geometry::hierarchy::geometry_node_kind::GeometryNodeKind;
use crate::geometry::level::geometry_level_request::GeometryLevelRequest;
use crate::geometry::level::geometry_level_stats::GeometryLevelStats;
use crate::geometry::level::geometry_packed_visual::GeometryPackedVisual;
use crate::geometry::level::geometry_shader_table::GeometryShaderTable;
use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::model::geometry_models::GeometryModels;
use crate::geometry::split::geometry_splits::GeometrySplits;
use crate::geometry::surface::geometry_base_coordinates::GeometryBaseCoordinates;
use crate::geometry::surface::geometry_normals::GeometryNormals;
use crate::geometry::surface::geometry_tangents::GeometryTangents;
use crate::geometry::visual::geometry_visual::GeometryVisual;
use crate::geometry::visual::geometry_visuals::GeometryVisuals;
use crate::geometry::visual::geometry_visuals_request::GeometryVisualsRequest;
use crate::input::compiler_shaders::CompilerShaders;
use crate::input::compiler_texture::CompilerTexture;
use crate::input::compiler_textures::CompilerTextures;
use crate::light::bake::light_bake::LightBake;
use crate::light::bake::light_bake_input::LightBakeInput;
use crate::light::bake::light_bake_result::LightBakeResult;
use crate::light::bake::light_baked::LightBaked;
use crate::light::bake::light_baker::LightBaker;
use crate::light::implicit::implicit_map::ImplicitMap;
use crate::light::light_draft::LightDraft;
use crate::light::lightmap::atlas::lightmap_images::LightmapImages;
use crate::light::source::light_layers::LightLayers;

/// Everything xrLC writes for a level's geometry from its `build.prj`, lit by the light baker or with neutral light.
#[derive(Debug)]
pub(crate) struct GeometryLevel {
  /// `level`.
  pub(crate) record: LevelRecord,
  /// `level.geom`.
  pub(crate) geometry: LevelGeomBuffers,
  /// `level.geomx`.
  pub(crate) fast: LevelGeomBuffers,
  /// `level.cform`.
  pub(crate) collision: LevelCformGeometry,
  /// `build.lights`.
  pub(crate) lights: LevelLightsFile,
  /// Each lightmap page's two textures: the baked pages
  /// ([`LightmapAtlas::compose_all`](crate::light::lightmap::atlas::lightmap_atlas::LightmapAtlas::compose_all)), or
  /// the one pair of neutral light ([`LightDraft::get_lightmaps`]).
  pub(crate) lightmaps: LightmapImages,
  /// Each implicitly lit texture's maps, such as terrain's: baked, or neutral ([`LightDraft::get_implicit_map`]) where
  /// the bake did not light it.
  pub(crate) implicit_maps: Vec<ImplicitMap>,
  /// What the compile made, for its report.
  pub(crate) stats: GeometryLevelStats,
  /// How the light was baked, for the light step's report; none for the neutral light.
  pub(crate) light: Option<LightBake>,
  /// The compile's phases in order, the bake's apart in `light`.
  pub(crate) phases: Vec<LevelCompilePhase>,
}

impl GeometryLevel {
  /// `XRCL_PRODUCTION_VERSION`, the version the engine asserts a level carries.
  pub(crate) const VERSION: u16 = 14;

  /// What a job reports the compile under: its phases, the mesh, the light, the visuals and tree, and the packing.
  pub(crate) const PROGRESS_PHASES: &'static str = "geometry phases";

  /// How many phases [`Self::PROGRESS_PHASES`] counts.
  const PHASES: u64 = 4;

  /// Compiles the request's project through xrLC's geometry phases, then bakes its light ([`LightBaker::bake`]) where
  /// asked, whose pages decide which splits join into a visual; else every lightmapped visual takes the neutral pair
  /// ([`LightDraft`]). `on_ray_model` takes the ray model once it is built, seconds in, so what only traces through it
  /// need not wait for the light.
  ///
  /// # Errors
  ///
  /// Returns an error where a phase refuses the project, for a static light layer `build.prj` lacks, where
  /// `on_ray_model` or the bake fails, and when the job is cancelled.
  pub(crate) fn compile(
    request: &GeometryLevelRequest<'_>,
    on_ray_model: impl FnOnce(&BuildCformFile) -> XrfResult,
  ) -> XrfResult<Self> {
    let GeometryLevelRequest {
      project,
      library,
      textures,
      quality,
      job,
      ..
    } = *request;
    let scope: JobScope = job.enter(Self::PROGRESS_PHASES, Some(Self::PHASES));
    let mut phases: LevelCompilePhases = LevelCompilePhases::default();
    let shaders: CompilerShaders = CompilerShaders::resolve(project, library)?;
    let mesh: GeometryMesh = phases.time("mesh", || -> XrfResult<GeometryMesh> {
      let mut mesh: GeometryMesh = GeometryMesh::load(project)?;

      mesh.optimize(project.params.weld_distance)?;
      mesh.tessellate();

      Ok(mesh)
    })?;
    let ((normals, coordinates, (ray_model, tangents)), collision) = phases.join(
      |phases| {
        let normals: GeometryNormals = phases.time("normals", || GeometryNormals::of(&mesh));
        let coordinates: GeometryBaseCoordinates =
          phases.time("coordinates", || GeometryBaseCoordinates::of(&mesh, &normals));
        let traced: (XrfResult<BuildCformFile>, GeometryTangents) = phases.join(
          |phases| {
            phases.time("ray model", || {
              GeometryRayModel::build(&mesh, &normals, &coordinates, project, &shaders)
            })
          },
          |phases| phases.time("tangents", || GeometryTangents::of(&mesh, &normals, &coordinates)),
        );

        (normals, coordinates, traced)
      },
      |phases| phases.time("collision", || GeometryCollision::build(&mesh, project, &shaders)),
    );
    let collision: LevelCformGeometry = collision?;
    let ray_model: BuildCformFile = ray_model?;

    // Handed on once nothing above is waited for: what it starts may be a job of many seconds, which a thread waiting in
    // a join would take whole.
    phases.time("ray model encoded", || on_ray_model(&ray_model))?;

    let lights: LevelLightsFile = LightLayers::build(project, quality)?;

    Self::finish_phase(job, &scope)?;

    let (mut splits, light): (GeometrySplits, Option<LightBakeResult>) = match request.light {
      Some(tracing) => {
        let LightBaked { splits, light } = LightBaker::bake(&LightBakeInput {
          level: request,
          tracing,
          mesh: &mesh,
          normals: &normals,
          coordinates: &coordinates,
          shaders: &shaders,
          ray_model: &ray_model,
          lights: &lights,
        })?;

        (splits, Some(light))
      }
      None => (
        phases.time("splits", || GeometrySplits::cut(&mesh, &shaders, None).splits),
        None,
      ),
    };

    Self::finish_phase(job, &scope)?;

    let (visuals, models) = phases.join(
      |phases| {
        phases.time("visuals", || {
          // Splits on one lightmap page only are joined, so the light decides the visuals.
          splits.merge(&mesh, light.as_ref().map(|light| light.faces.pages.as_slice()));

          GeometryVisuals::build(&GeometryVisualsRequest {
            mesh: &mesh,
            normals: &normals,
            coordinates: &coordinates,
            tangents: &tangents,
            splits: &splits,
            project,
            shaders: &shaders,
            textures,
            lights: light.as_ref().map(|light| light.vertices.as_slice()),
            lightmaps: light.as_ref().map(|light| &light.faces),
          })
        })
      },
      |phases| {
        phases.time("models", || {
          GeometryModels::build(project, &shaders, textures, light.as_ref().map(|light| &light.models))
        })
      },
    );
    let visuals: GeometryVisuals = visuals?;
    let models: GeometryModels = models?;
    let hierarchy: GeometryHierarchy =
      phases.time("hierarchy", || GeometryHierarchy::build(&visuals, &models, project))?;

    Self::finish_phase(job, &scope)?;

    let header: LevelHeaderChunk = LevelHeaderChunk {
      xrlc_version: Self::VERSION,
      xrlc_quality: project.params.quality,
    };
    let mut geometry: LevelGeomPacker = LevelGeomPacker::default();
    let mut fast: LevelGeomPacker = LevelGeomPacker::default();
    let mut slide_windows: Vec<LevelGeomSlideWindowItem> = Vec::new();
    let (packed_models, packed_visuals) = phases.time(
      "buffers",
      || -> XrfResult<(Vec<Vec<GeometryPackedVisual>>, Vec<GeometryPackedVisual>)> {
        Ok((
          models.pack(&mut geometry, &mut slide_windows)?,
          visuals.pack(&mut geometry, &mut fast)?,
        ))
      },
    )?;
    let mut table: GeometryShaderTable = GeometryShaderTable::default();

    // An empty first entry, then the glows', then the visuals' as they are saved, as xrLC orders the table.
    table.register("")?;

    let glows: Vec<LevelGlow> = project
      .glows
      .iter()
      .map(|glow| {
        Ok(LevelGlow {
          position: glow.position,
          radius: glow.size,
          shader: table.register(&Self::get_dress(project, textures, glow.material)?)?,
        })
      })
      .collect::<XrfResult<_>>()?;
    let mut records: Vec<LevelVisualRecord> = Vec::with_capacity(hierarchy.nodes.len());
    // The node each tree stands at, where a LOD's children start.
    let tree_nodes: HashMap<u32, usize> = hierarchy
      .nodes
      .iter()
      .enumerate()
      .filter_map(|(index, node)| match node.kind {
        GeometryNodeKind::Tree(tree) => Some((tree, index)),
        _ => None,
      })
      .collect();

    for node in &hierarchy.nodes {
      let bounds: &GeometryBounds = &node.bounds;
      let header = |model_type: OgfModelType, shader_id: u16| OgfHeaderChunk {
        version: 4,
        model_type: model_type.to_raw(),
        shader_id,
        bounding_box: bounds.bounds,
        bounding_sphere: Sphere {
          center: bounds.center,
          radius: bounds.radius,
        },
      };

      records.push(match &node.kind {
        GeometryNodeKind::Visual(index) => {
          let visual = &visuals.visuals[*index as usize];
          let placed: &GeometryPackedVisual = &packed_visuals[*index as usize];

          let model_type: OgfModelType = if visual.windows.is_some() {
            OgfModelType::Progressive
          } else {
            OgfModelType::Normal
          };

          LevelVisualRecord {
            header: header(model_type, table.register(&visual.shader)?),
            geometry: Some(Self::get_container(placed, visual.vertices.len(), visual.faces.len())?),
            swi: visual.windows.as_deref().map(Self::get_windows),
            fastpath: placed
              .fast_vertices
              .zip(placed.fast_indices)
              .map(|(vertices, indices)| -> XrfResult<OgfFastpathChunk> {
                Ok(OgfFastpathChunk {
                  geometry: OgfGeometryContainerChunk {
                    vertex_buffer_id: vertices.buffer,
                    vertex_base: vertices.start,
                    vertex_count: Self::get_count(visual.fast_vertices.len(), "fast path vertices")?,
                    index_buffer_id: indices.buffer,
                    index_base: indices.start,
                    index_count: Self::get_count(visual.fast_faces.len() * 3, "fast path indices")?,
                  },
                  swi: visual.fast_windows.as_deref().map(Self::get_windows),
                })
              })
              .transpose()?,
            tree: None,
            swi_container: None,
            children: None,
            lod: None,
          }
        }
        GeometryNodeKind::Tree(index) => {
          let tree = &models.trees[*index as usize];
          let visual = &models.models[tree.model as usize].visuals[tree.visual as usize];

          let placed: &GeometryPackedVisual = &packed_models[tree.model as usize][tree.visual as usize];
          let model_type: OgfModelType = if placed.slide_window.is_some() {
            OgfModelType::TreePm
          } else {
            OgfModelType::TreeSt
          };

          LevelVisualRecord {
            header: header(model_type, table.register(&visual.shader)?),
            geometry: Some(Self::get_container(placed, visual.vertices.len(), visual.faces.len())?),
            swi: None,
            fastpath: None,
            tree: Some(OgfTreeDefinitionChunk {
              transform: tree.transform,
              scale: OgfTreeColor::from(tree.scale),
              bias: OgfTreeColor::from(tree.bias),
            }),
            swi_container: placed
              .slide_window
              .map(|index| OgfSwiContainerChunk { ext_swib_index: index }),
            children: None,
            lod: None,
          }
        }
        GeometryNodeKind::Lod(index) => {
          let lod = &models.lods[*index as usize];
          let first_tree: usize = lod
            .trees
            .first()
            .and_then(|tree| tree_nodes.get(tree).copied())
            .ok_or_else(|| XrfError::internal("A LOD stands over no tree node"))?;
          let material: u16 = u16::try_from(lod.material)
            .map_err(|_| XrfError::invalid(format!("A LOD names material {}", lod.material)))?;

          LevelVisualRecord {
            header: header(
              OgfModelType::Lod,
              table.register(&Self::get_dress(project, textures, u32::from(material))?)?,
            ),
            geometry: None,
            swi: None,
            fastpath: None,
            tree: None,
            swi_container: None,
            children: Some(
              (Self::get_count(first_tree, "visuals")?..Self::get_count(first_tree + lod.trees.len(), "visuals")?)
                .collect(),
            ),
            lod: Some(OgfLodDefinitionChunk {
              facets: lod.faces.map(|face| OgfLodFacet {
                vertices: face.map(|vertex| OgfLodVertex {
                  position: vertex.position,
                  texture_coordinate: vertex.texture_coordinate,
                  rgb_hemi: u32::from_le_bytes([vertex.light[2], vertex.light[1], vertex.light[0], vertex.light[3]]),
                  sun: vertex.sun,
                  padding: [0; OgfLodVertex::PADDING],
                }),
              }),
            }),
          }
        }
        GeometryNodeKind::Hierarchy(children) => LevelVisualRecord {
          header: header(OgfModelType::Hierarchy, 0),
          geometry: None,
          swi: None,
          fastpath: None,
          tree: None,
          swi_container: None,
          children: Some(children.clone()),
          lod: None,
        },
      });
    }

    let stats: GeometryLevelStats = GeometryLevelStats {
      visuals: visuals.visuals.len(),
      triangles: visuals.visuals.iter().map(GeometryVisual::get_triangle_count).sum(),
      progressive: visuals
        .visuals
        .iter()
        .chain(models.models.iter().flat_map(|model| &model.visuals))
        .filter(|visual| visual.windows.is_some())
        .count(),
      trees: models.trees.len(),
      sectors: hierarchy.sectors.len(),
    };
    let (lightmaps, mut implicit_maps, light) = match light {
      Some(light) => (light.lightmaps, light.implicit_maps, Some(light.bake)),
      None => (LightDraft::get_lightmaps(), Vec::new(), None),
    };

    // A visual of an implicitly lit texture names its `_lm` whether or not the bake lit it, so an unlit one gets
    // neutral maps rather than drawing with none.
    for texture in Self::get_implicitly_lit(&visuals, project, textures) {
      if !implicit_maps.iter().any(|map| map.name == texture.name) {
        let image: RgbaImage = CompilerTextures::read_implicit_image(request.texture_files, &texture.name)?;

        implicit_maps.push(LightDraft::get_implicit_map(texture.name.clone(), &image));
      }
    }

    Self::finish_phase(job, &scope)?;

    Ok(Self {
      record: LevelRecord {
        header: header.clone(),
        portals: Some(
          project
            .portals
            .iter()
            .map(|portal| LevelPortal {
              sector_front: portal.sector_front,
              sector_back: portal.sector_back,
              vertices: portal.vertex_slots.to_vec(),
              vertex_count: portal.vertex_count,
            })
            .collect(),
        ),
        lights: Some(project.dynamic_lights.iter().map(|light| light.light.clone()).collect()),
        glows: Some(glows),
        visuals: Some(records),
        shaders: Some(LevelShadersChunk {
          entries: table
            .get_entries()
            .iter()
            .map(|entry| LevelShaderEntry::parse(entry))
            .collect(),
        }),
        sectors: Some(
          hierarchy
            .sectors
            .iter()
            .map(|sector| LevelSector {
              portals: sector.portals.clone(),
              root: sector.root,
            })
            .collect(),
        ),
      },
      geometry: geometry.into_buffers(header.clone(), slide_windows),
      fast: fast.into_buffers(header, Vec::new()),
      collision,
      lights,
      lightmaps,
      implicit_maps,
      stats,
      light,
      phases: phases.into_phases(),
    })
  }

  /// The `level.cform` file of the collision form.
  ///
  /// # Errors
  ///
  /// Returns an error for a form of no vertex.
  pub(crate) fn get_collision_file(&self) -> XrfResult<LevelCformFile> {
    Ok(LevelCformFile {
      header: LevelCformHeader::of(&self.collision)?,
    })
  }

  /// Counts a phase as done, then stops where the job is cancelled.
  fn finish_phase(job: &JobHandle, scope: &JobScope) -> XrfResult {
    scope.advance();
    job.check_cancelled()
  }

  /// The implicitly lit textures `visuals` use, each once, in `build.prj`'s texture order as the bake lights them.
  fn get_implicitly_lit<'t>(
    visuals: &GeometryVisuals,
    project: &BuildPrjFile,
    textures: &'t [CompilerTexture],
  ) -> Vec<&'t CompilerTexture> {
    let used: BTreeSet<u16> = visuals
      .visuals
      .iter()
      .filter_map(|visual| project.materials.get(usize::from(visual.material)))
      .map(|material| material.texture)
      .collect();

    used
      .into_iter()
      .filter_map(|texture| textures.get(usize::from(texture)))
      .filter(|texture| texture.is_implicitly_lit)
      .collect()
  }

  /// A material's shader table entry, `<render shader>/<texture>`, as glows and LODs are dressed.
  fn get_dress(project: &BuildPrjFile, textures: &[CompilerTexture], material: u32) -> XrfResult<String> {
    let entry = project
      .materials
      .get(material as usize)
      .ok_or_else(|| XrfError::invalid(format!("Material {material} is not in build.prj")))?;
    let shader = project
      .render_shaders
      .get(usize::from(entry.shader))
      .ok_or_else(|| XrfError::invalid(format!("Material {material} names render shader {}", entry.shader)))?;
    let texture: &CompilerTexture = textures
      .get(usize::from(entry.texture))
      .ok_or_else(|| XrfError::invalid(format!("Material {material} names texture {}", entry.texture)))?;

    Ok(format!("{}/{}", shader.name.value, texture.name))
  }

  /// A progressive visual's windows as `OGF_SWIDATA` holds them.
  fn get_windows(windows: &[ProgressiveWindow]) -> OgfSwiDataChunk {
    OgfSwiDataChunk {
      reserved: [0; 4],
      windows: windows
        .iter()
        .map(|window| OgfSlideWindow {
          offset: window.offset,
          num_tris: window.triangles,
          num_verts: window.vertices,
        })
        .collect(),
    }
  }

  /// A visual's geometry container: where its vertices and indices were packed, and how many.
  ///
  /// # Errors
  ///
  /// Returns an error for a count past the file's 32 bits.
  fn get_container(
    placed: &GeometryPackedVisual,
    vertices: usize,
    faces: usize,
  ) -> XrfResult<OgfGeometryContainerChunk> {
    Ok(OgfGeometryContainerChunk {
      vertex_buffer_id: placed.vertices.buffer,
      vertex_base: placed.vertices.start,
      vertex_count: Self::get_count(vertices, "vertices")?,
      index_buffer_id: placed.indices.buffer,
      index_base: placed.indices.start,
      index_count: Self::get_count(faces * 3, "indices")?,
    })
  }

  /// `count` of `what` as the level's files write it, refused past their 32 bits.
  fn get_count(count: usize, what: &str) -> XrfResult<u32> {
    u32::try_from(count).map_err(|_| XrfError::invalid(format!("{count} {what} pass a level's 32-bit counts")))
  }
}
