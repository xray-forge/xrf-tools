use std::sync::Arc;

use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_material::Material;
use xrf_material_xray_import::XrayTextureScope;
use xrf_renderer_contract::{
  RenderAssetSource, RenderLevelDetails, RenderLevelParticles, RenderLevelSource, RenderLevelSpawn,
  RenderModelSkeleton, RenderSpawnCategory, RenderSpawnModel, RenderSpawnModels, RenderSpawnObject,
  RenderTextureQuality, StaticObjectHemisphere,
};
use xrf_renderer_host::TextureResolver;
use xrf_renderer_xray_import::RenderSkeletonImport;
use xrf_vfs::XrayVfsHost;
use xrf_visual::{AnimatedSkeleton, LightDescription, VisualPackage, VisualPoser};
use xrf_world::{WorldLevelSource, WorldLevelWeather, WorldSector};

use crate::scene::SceneModel;

/// Scene of one model at the origin, without a level.
///
/// Textures come from the roots the model was read from, and the skin is kept so the renderer can pose it by its
/// motions.
pub struct ModelScene {
  model: Arc<SceneModel>,
  vfs: Arc<XrayVfsHost>,
  /// Position in each submesh's detail levels: 0 for the finest, 1 for the coarsest.
  detail: f32,
  /// Texture quality, used instead of the renderer's own setting (`RenderSettings::texture_quality`).
  texture_quality: RenderTextureQuality,
  /// Resolved texture references, in the shared scope.
  textures: TextureResolver,
}

impl ModelScene {
  /// Index of the scene's only object, the model.
  const MODEL_OBJECT: u32 = 0;

  /// Transform of the model, sixteen floats in column order.
  const IDENTITY: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
  ];

  /// Creates the scene of `model` at detail position `detail`, reading files through `vfs` and loading textures at full
  /// size.
  pub fn new(model: Arc<SceneModel>, vfs: Arc<XrayVfsHost>, detail: f32) -> Self {
    let textures: TextureResolver = TextureResolver::new(model.roots.clone(), XrayTextureScope::shared(), []);

    Self {
      model,
      vfs,
      detail,
      texture_quality: RenderTextureQuality::Full,
      textures,
    }
  }

  /// Sets the texture quality.
  pub fn with_texture_quality(self, texture_quality: RenderTextureQuality) -> Self {
    Self {
      texture_quality,
      ..self
    }
  }
}

impl RenderAssetSource for ModelScene {
  fn get_texture_scope(&self, reference: &str) -> &str {
    self.textures.get_texture_scope(&self.vfs, reference)
  }

  fn get_texture_quality(&self) -> Option<RenderTextureQuality> {
    Some(self.texture_quality)
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    self.textures.read(&self.vfs, reference)
  }

  fn read_texture_sequence(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    self.textures.read_sequence(&self.vfs, reference)
  }

  fn is_texture_sequence(&self, reference: &str) -> bool {
    self.textures.is_sequence(&self.vfs, reference)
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

  fn get_materials(&self) -> &[Material] {
    &[]
  }
}

impl WorldLevelSource for ModelScene {
  fn pack_sector(&self, sector: u32) -> XrfResult<WorldSector> {
    Err(XrfError::not_found(format!("A model has no sector {sector}")))
  }

  fn read_lights(&self) -> XrfResult<Vec<LightDescription>> {
    Ok(Vec::new())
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

  /// Returns the model under every name asked for.
  fn read_spawn_models(&self, names: &[String], _: Option<&str>) -> XrfResult<RenderSpawnModels> {
    let package: &VisualPackage = &self.model.package;
    let skeleton: Option<RenderModelSkeleton> = RenderSkeletonImport::import(&package.description);

    Ok(RenderSpawnModels {
      models: names
        .iter()
        .map(|name| RenderSpawnModel {
          name: name.clone(),
          // The skin is kept when the renderer can pose it, or else frozen as stored.
          package: if skeleton.is_some() {
            package.clone()
          } else {
            VisualPoser::pose(package, None)
          },
          materials: self.model.list_materials(),
          skeleton: skeleton.clone(),
        })
        .collect(),
      failures: Vec::new(),
    })
  }

  /// Returns open sky on every side, because no level shades the model.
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
    if let Some(skeleton) = &self.model.skeleton {
      return Ok(Arc::clone(skeleton));
    }

    let Some(motions) = self.model.motions.as_ref() else {
      return Err(XrfError::not_found("The model carries no bind pose to animate"));
    };

    Ok(Arc::new(motions.read_skeleton(
      &self.vfs.search(&self.model.roots)?,
      &self.model.dependencies,
    )?))
  }
}
