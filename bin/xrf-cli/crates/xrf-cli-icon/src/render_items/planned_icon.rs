use xrf_icon_renderer::IconRenderConfig;
use xrf_item::Item;

/// Icon that a run is to draw.
pub(crate) struct PlannedIcon<'a> {
  pub(crate) item: &'a Item,
  pub(crate) render: IconRenderConfig,
  /// Name of its file.
  pub(crate) name: String,
}
