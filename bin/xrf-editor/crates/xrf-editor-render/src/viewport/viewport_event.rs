use serde::{Deserialize, Serialize};
use xrf_renderer_contract::RenderViewportEvent;
use xrf_world::WorldViewportEvent;

/// Event a native viewport sends its page, from the renderer or from the world it shows.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ViewportEvent {
  Render(RenderViewportEvent),
  World(WorldViewportEvent),
}
