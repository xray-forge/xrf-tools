use xray_light_anim::LightAnimFile;
use xrf_collections::HashMap;
use xrf_environment::{Thunderbolt, ThunderboltKey};
use xrf_level_source::LevelWeatherSource;
use xrf_material::MaterialBlend;
use xrf_material_xray_import::{XrayMaterialImport, XraySurfaceResolver};
use xrf_visual::LightAnimatorDescription;

use crate::report::LevelPresentationReport;
use crate::weather::render::{LevelThunderbolt, LevelThunderboltGradient, LevelThunderboltModel, LevelWeatherModel};

/// Reads bolts, adding each model and colour animation once and looking up missing ones once.
pub(super) struct LevelBoltReader<'s, 'a> {
  source: &'s LevelWeatherSource<'a>,
  resolver: XraySurfaceResolver,
  animations: Option<LightAnimFile>,
  pub(super) models: Vec<LevelThunderboltModel>,
  model_indices: HashMap<String, Option<u32>>,
  pub(super) animators: Vec<LightAnimatorDescription>,
  animator_indices: HashMap<String, Option<u32>>,
}

/// Keys of one of a bolt's two gradients.
#[derive(Clone, Copy)]
struct GradientKeys {
  opacity: ThunderboltKey,
  radius: ThunderboltKey,
  shader: ThunderboltKey,
  texture: ThunderboltKey,
}

impl<'s, 'a> LevelBoltReader<'s, 'a> {
  /// Top gradient keys.
  const TOP_KEYS: GradientKeys = GradientKeys {
    opacity: ThunderboltKey::GradientTopOpacity,
    radius: ThunderboltKey::GradientTopRadius,
    shader: ThunderboltKey::GradientTopShader,
    texture: ThunderboltKey::GradientTopTexture,
  };

  /// Centre gradient keys.
  const CENTER_KEYS: GradientKeys = GradientKeys {
    opacity: ThunderboltKey::GradientCenterOpacity,
    radius: ThunderboltKey::GradientCenterRadius,
    shader: ThunderboltKey::GradientCenterShader,
    texture: ThunderboltKey::GradientCenterTexture,
  };

  /// Opens a reader over the level's weather source, reading colour animations once.
  pub(super) fn open(source: &'s LevelWeatherSource<'a>) -> Self {
    Self {
      animations: source
        .search
        .read(LightAnimFile::FILE_NAME)
        .and_then(LightAnimFile::read_from_bytes)
        .inspect_err(|error| LevelPresentationReport::uncoloured_thunderbolts(LightAnimFile::FILE_NAME, error))
        .ok(),
      animator_indices: HashMap::new(),
      animators: Vec::new(),
      model_indices: HashMap::new(),
      models: Vec::new(),
      resolver: XraySurfaceResolver::open(source.search, source.scope.clone()),
      source,
    }
  }

  /// Reads a bolt as the engine loads it, adding its model and colour animation once.
  pub(super) fn read_bolt(&mut self, name: &str, bolt: &Thunderbolt) -> LevelThunderbolt {
    let engine = self.source.catalog.engine;

    LevelThunderbolt {
      center: self.read_gradient(bolt, Self::CENTER_KEYS),
      color: self.find_animator(bolt.get_text(ThunderboltKey::ColorAnim, engine)),
      model: self.find_model(bolt.get_text(ThunderboltKey::LightningModel, engine)),
      name: name.to_owned(),
      top: self.read_gradient(bolt, Self::TOP_KEYS),
    }
  }

  /// Finds the model under `meshes`, as `CreateModel` does.
  fn find_model(&mut self, name: &str) -> Option<u32> {
    if name.is_empty() {
      return None;
    }

    if let Some(index) = self.model_indices.get(name) {
      return *index;
    }

    let found: Option<u32> = self
      .source
      .read_model(&format!("meshes\\{name}"))
      .inspect_err(|error| LevelPresentationReport::undrawn_thunderbolt_model(name, error))
      .ok()
      .map(|model| {
        self.models.push(LevelThunderboltModel {
          blend: self.read_blend(&model.shader, &model.texture),
          mesh: LevelWeatherModel::of(&model, self.source.locate(&model.texture)),
          name: name.to_owned(),
        });

        (self.models.len() - 1) as u32
      });

    self.model_indices.insert(name.to_owned(), found);

    found
  }

  /// Finds an animation by exact name, as `LALib.FindItem` does.
  fn find_animator(&mut self, name: &str) -> Option<u32> {
    if let Some(index) = self.animator_indices.get(name) {
      return *index;
    }

    let found: Option<u32> = self.animations.as_ref().and_then(|file| {
      let item = file.find_item(name)?;

      self.animators.push(LightAnimatorDescription::of(item, file.is_bgr()));

      Some((self.animators.len() - 1) as u32)
    });

    self.animator_indices.insert(name.to_owned(), found);

    found
  }

  fn read_gradient(&self, bolt: &Thunderbolt, keys: GradientKeys) -> LevelThunderboltGradient {
    let engine = self.source.catalog.engine;
    let texture: &str = bolt.get_text(keys.texture, engine);

    LevelThunderboltGradient {
      blend: self.read_blend(bolt.get_text(keys.shader, engine), texture),
      opacity: bolt.get_number(keys.opacity, engine),
      radius: bolt.get_vector(keys.radius, engine),
      texture: self.source.locate(texture),
    }
  }

  fn read_blend(&self, shader: &str, texture: &str) -> MaterialBlend {
    XrayMaterialImport::read_thunderbolt_blend(&self.resolver.describe(shader, &[texture.to_owned()]))
  }
}
