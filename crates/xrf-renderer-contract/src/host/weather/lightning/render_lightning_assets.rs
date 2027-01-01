use crate::host::weather::lightning::render_lightning_bolt::RenderLightningBolt;
use crate::host::weather::lightning::render_lightning_model::RenderLightningModel;

/// Bolts that the weather's lightning can strike with, and the models they share.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderLightningAssets {
  pub bolts: Vec<RenderLightningBolt>,
  pub models: Vec<RenderLightningModel>,
}

impl RenderLightningAssets {
  /// Lists the textures of every bolt, which a view requests ahead, so the first strike draws with them.
  pub fn list_textures(&self) -> impl Iterator<Item = &str> {
    self
      .models
      .iter()
      .map(|model| model.mesh.texture.as_str())
      .chain(
        self
          .bolts
          .iter()
          .flat_map(|bolt| [bolt.top.texture.as_str(), bolt.center.texture.as_str()]),
      )
      .filter(|texture| !texture.is_empty())
  }
}
