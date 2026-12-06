use std::sync::Arc;

use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::SessionSnapshot;
use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_material::{XraySurfaceDescriptor, XrayTextureScope};
use xrf_renderer::{
  RenderAssetSource, RenderLevelDetails, RenderLevelParticles, RenderLevelSource, RenderLevelSpawn,
  RenderModelSkeleton, RenderSpawnCategory, RenderSpawnLighting, RenderSpawnModel, RenderSpawnModels,
  RenderSpawnObject,
};
use xrf_renderer_host::TextureResolver;
use xrf_visual::{AnimatedSkeleton, LightsDescription, SectorPackage, VisualPackage, VisualPoser};
use xrf_world::{WorldLevelSource, WorldLevelWeather};

use crate::model::SelectedVisual;

/// The open model as the native renderer draws it: a scene of one object and no level, its textures read from the
/// roots it was opened in, and its skin kept for the renderer to pose by the motions it plays.
pub struct VisualRenderSource {
  visual: Arc<SessionSnapshot<SelectedVisual>>,
  assets: AssetMountState,
  /// How far down each submesh's collapse chain to draw: zero its finest level, one its coarsest.
  detail: f32,
  /// Where each texture reference resolved once asked for, in the shared scope.
  textures: TextureResolver,
}

impl VisualRenderSource {
  /// The one object an asset scene stands: the open model at the origin.
  const MODEL_OBJECT: u32 = 0;

  /// Where it stands, sixteen floats column by column.
  const IDENTITY: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
  ];

  /// The model `visual` holds, drawn `detail` down its collapse chain.
  pub fn new(visual: Arc<SessionSnapshot<SelectedVisual>>, assets: AssetMountState, detail: f32) -> Self {
    let textures: TextureResolver =
      TextureResolver::new(visual.description.roots.clone(), XrayTextureScope::shared(), []);

    Self {
      visual,
      assets,
      detail,
      textures,
    }
  }
}

impl RenderAssetSource for VisualRenderSource {
  fn get_texture_scope(&self) -> &str {
    self.textures.get_scope_key()
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    self.textures.read(self.assets.get_host(), reference)
  }

  fn read_texture_sequence(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    self.textures.read_sequence(self.assets.get_host(), reference)
  }

  fn forget_textures(&self, names: &[String]) {
    self.textures.forget(names);
  }

  fn get_texture_stamp(&self, reference: &str) -> Option<u64> {
    self.textures.get_stamp(self.assets.get_host(), reference)
  }
}

impl RenderLevelSource for VisualRenderSource {
  fn get_sector_count(&self) -> u32 {
    0
  }

  fn get_surfaces(&self) -> &[XraySurfaceDescriptor] {
    &[]
  }
}

impl WorldLevelSource for VisualRenderSource {
  fn pack_sector(&self, sector: u32) -> XrfResult<SectorPackage> {
    Err(XrfError::new_not_found_error(format!("A model has no sector {sector}")))
  }

  fn read_lights(&self) -> XrfResult<LightsDescription> {
    Ok(LightsDescription::default())
  }

  fn read_weather(&self) -> XrfResult<WorldLevelWeather> {
    Ok(WorldLevelWeather::default())
  }

  fn read_weather_cycle(&self, name: &str) -> XrfResult<Vec<WeatherDescriptor>> {
    Err(XrfError::new_not_found_error(format!(
      "A model plays no weather '{name}'"
    )))
  }

  fn read_spawn(&self) -> XrfResult<RenderLevelSpawn> {
    Ok(RenderLevelSpawn {
      visuals: vec![self.visual.description.source.label().to_owned()],
      objects: vec![RenderSpawnObject {
        index: Self::MODEL_OBJECT,
        group: RenderSpawnCategory::Props.into(),
        visual: 0,
        transform: Self::IDENTITY,
      }],
      detail: self.detail,
    })
  }

  /// Returns the viewed visual under each name, posed as the viewer poses it.
  fn read_spawn_models(&self, names: &[String], _: Option<&str>) -> XrfResult<RenderSpawnModels> {
    let package: &VisualPackage = &self.visual.package;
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
          surfaces: self.visual.description.surfaces.clone(),
          skeleton: skeleton.clone(),
        })
        .collect(),
      // Open sky on every side: no level stands around it to shade its hemisphere.
      lighting: vec![RenderSpawnLighting {
        object: Self::MODEL_OBJECT,
        cube: [1.0; 6],
        sky: 1.0,
      }],
      failures: Vec::new(),
    })
  }

  fn read_details(&self) -> XrfResult<Option<RenderLevelDetails>> {
    Ok(None)
  }

  fn read_particles(&self) -> XrfResult<Option<RenderLevelParticles>> {
    Ok(None)
  }

  fn read_animations(&self, _: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    let Some(motions) = self.visual.motions.as_ref() else {
      return Err(XrfError::new_not_found_error(
        "The open visual carries no bind pose to animate",
      ));
    };
    // Read inside the roots the open used, so the animation files are looked for where the model's own references were.
    let search = self
      .assets
      .search(&self.visual.description.roots)
      .map_err(XrfError::new_invalid_error)?;

    Ok(Arc::new(
      motions.read_skeleton(&search, &self.visual.description.dependencies)?,
    ))
  }
}
