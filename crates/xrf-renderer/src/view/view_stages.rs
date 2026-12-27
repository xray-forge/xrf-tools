use crate::feature::effects::effect_stage::EffectStage;
use crate::feature::image::image_stage::ImageStage;
use crate::feature::lighting::lighting_stage::LightingStage;
use crate::feature::scene::scene_stage::SceneStage;
use crate::feature::view::view_feature::ViewFeature;

/// Stages of a view in drawing order: the scene, the lighting, the effects over the lit frame, and the shown image.
pub(crate) struct ViewStages {
  pub scene: SceneStage,
  pub lighting: LightingStage,
  pub effects: EffectStage,
  pub image: ImageStage,
}

impl ViewStages {
  /// Creates stages that have drawn nothing yet.
  pub(crate) fn new() -> Self {
    Self {
      scene: SceneStage::default(),
      lighting: LightingStage::default(),
      effects: EffectStage::new(),
      image: ImageStage::default(),
    }
  }

  /// Takes over the large GPU resources of `last`; a stage not listed holds none.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.lighting.reuse_resources(last.lighting);
    self.effects.reuse_resources(last.effects);
  }

  /// Iterates over every stage's units, to end their frame or restart them.
  pub(crate) fn list_mut(&mut self) -> impl Iterator<Item = &mut dyn ViewFeature> {
    let Self {
      scene,
      lighting,
      effects,
      image,
    } = self;

    scene
      .list_mut()
      .into_iter()
      .chain(lighting.list_mut())
      .chain(effects.list_mut())
      .chain(image.list_mut())
  }
}
