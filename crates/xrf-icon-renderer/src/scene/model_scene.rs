use std::sync::Arc;

use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_material::{XraySurfaceDescriptor, XrayTextureScope};
use xrf_renderer_contract::{
  RenderAssetSource, RenderLevelDetails, RenderLevelParticles, RenderLevelSource, RenderLevelSpawn,
  RenderModelSkeleton, RenderSpawnCategory, RenderSpawnModel, RenderSpawnModels, RenderSpawnObject,
  StaticObjectHemisphere,
};
use xrf_renderer_host::TextureResolver;
use xrf_vfs::XrayVfsHost;
use xrf_visual::{AnimatedSkeleton, LightsDescription, SectorPackage, VisualPackage, VisualPoser};
use xrf_world::{WorldLevelSource, WorldLevelWeather};

use crate::scene::SceneModel;
use crate::settings::IconQuality;

/// A scene of one model at the origin and no level: its textures read from the roots it was read in, and its skin kept
/// for the renderer to pose by the motions it plays.
pub struct ModelScene {
  model: Arc<SceneModel>,
  vfs: Arc<XrayVfsHost>,
  /// How far down each submesh's collapse chain to draw: zero its finest level, one its coarsest.
  detail: f32,
  /// How coarsely its textures load, whatever the renderer is set to (`RenderSettings::texture_lod`).
  texture_lod: u32,
  /// Where each texture reference resolved once asked for, in the shared scope.
  textures: TextureResolver,
}

impl ModelScene {
  /// The one object the scene stands: the model at the origin.
  const MODEL_OBJECT: u32 = 0;

  /// Where it stands, sixteen floats column by column.
  const IDENTITY: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
  ];

  /// The scene of `model`, its files read through `vfs`, drawn `detail` down its collapse chain and its textures loaded
  /// as they are stored, which costs little for the one model.
  pub fn new(model: Arc<SceneModel>, vfs: Arc<XrayVfsHost>, detail: f32) -> Self {
    let textures: TextureResolver = TextureResolver::new(model.roots.clone(), XrayTextureScope::shared(), []);

    Self {
      model,
      vfs,
      detail,
      texture_lod: IconQuality::FULL_TEXTURE_LOD,
      textures,
    }
  }

  /// The same with its textures loaded at `texture_lod`.
  pub fn with_texture_lod(self, texture_lod: u32) -> Self {
    Self { texture_lod, ..self }
  }
}

impl RenderAssetSource for ModelScene {
  fn get_texture_scope(&self, reference: &str) -> &str {
    self.textures.get_texture_scope(&self.vfs, reference)
  }

  fn get_texture_lod(&self) -> Option<u32> {
    Some(self.texture_lod)
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    self.textures.read(&self.vfs, reference)
  }

  fn read_texture_sequence(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    self.textures.read_sequence(&self.vfs, reference)
  }

  fn forget_textures(&self, names: &[String]) {
    self.textures.forget(names);
  }

  fn get_texture_stamp(&self, reference: &str) -> Option<u64> {
    self.textures.get_stamp(&self.vfs, reference)
  }
}

impl RenderLevelSource for ModelScene {
  fn get_sector_count(&self) -> u32 {
    0
  }

  fn get_surfaces(&self) -> &[XraySurfaceDescriptor] {
    &[]
  }
}

impl WorldLevelSource for ModelScene {
  fn pack_sector(&self, sector: u32) -> XrfResult<SectorPackage> {
    Err(XrfError::not_found(format!("A model has no sector {sector}")))
  }

  fn read_lights(&self) -> XrfResult<LightsDescription> {
    Ok(LightsDescription::default())
  }

  fn read_weather(&self) -> XrfResult<WorldLevelWeather> {
    Ok(WorldLevelWeather::default())
  }

  fn read_weather_cycle(&self, name: &str) -> XrfResult<Vec<WeatherDescriptor>> {
    Err(XrfError::not_found(format!("A model plays no weather '{name}'")))
  }

  fn read_spawn(&self) -> XrfResult<RenderLevelSpawn> {
    Ok(RenderLevelSpawn {
      visuals: vec![self.model.label.clone()],
      objects: vec![RenderSpawnObject {
        index: Self::MODEL_OBJECT,
        group: RenderSpawnCategory::Props.into(),
        visual: 0,
        transform: Self::IDENTITY,
      }],
      detail: self.detail,
    })
  }

  /// Returns the model under each name, posed as its viewport poses it.
  fn read_spawn_models(&self, names: &[String], _: Option<&str>) -> XrfResult<RenderSpawnModels> {
    let package: &VisualPackage = &self.model.package;
    let skeleton: Option<RenderModelSkeleton> = RenderModelSkeleton::of_visual(&package.description);

    Ok(RenderSpawnModels {
      models: names
        .iter()
        .map(|name| RenderSpawnModel {
          name: name.clone(),
          // Its skin kept where the renderer can pose it, and baked away as stored where it cannot.
          package: if skeleton.is_some() {
            VisualPackage {
              description: package.description.clone(),
              buffer: package.buffer.clone(),
            }
          } else {
            VisualPoser::pose(package, None)
          },
          surfaces: self.model.surfaces.clone(),
          skeleton: skeleton.clone(),
        })
        .collect(),
      failures: Vec::new(),
    })
  }

  /// Open sky on every side: no level stands about its objects to shade their hemispheres.
  fn get_fallback_hemisphere(&self) -> Option<StaticObjectHemisphere> {
    Some(StaticObjectHemisphere::OPEN)
  }

  fn read_details(&self) -> XrfResult<Option<RenderLevelDetails>> {
    Ok(None)
  }

  fn read_particles(&self) -> XrfResult<Option<RenderLevelParticles>> {
    Ok(None)
  }

  fn read_animations(&self, _: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    let Some(motions) = self.model.motions.as_ref() else {
      return Err(XrfError::not_found("The model carries no bind pose to animate"));
    };

    Ok(Arc::new(motions.read_skeleton(
      &self.vfs.search(&self.model.roots)?,
      &self.model.dependencies,
    )?))
  }
}
