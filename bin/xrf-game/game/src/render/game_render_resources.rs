use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_renderer::RenderResources;
use xrf_renderer_host::PackagedRenderResources;

use crate::directories::game_resource::GameResource;

/// Renderer resources as the game finds them: assets from the renderer sources until the game is packaged, and the DXC
/// and DLSS runtimes beside the executable or where `cargo make fetch-sdks` puts them in the checkout.
pub struct GameRenderResources {
  resources: PackagedRenderResources,
}

impl GameRenderResources {
  /// Native libraries the renderer names in its resources and where the game finds each. DLSS loads from its runtime
  /// folder, which also holds the ray reconstruction library.
  const LIBRARIES: [GameResource; 2] = [
    GameResource {
      packaged: "dxc/dxcompiler.dll",
      checkout: concat!(env!("CARGO_MANIFEST_DIR"), "/../../../.sdks/dxc/dxcompiler.dll"),
    },
    GameResource {
      packaged: "dlss/nvngx_dlss.dll",
      checkout: concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../.sdks/dlss/lib/Windows_x86_64/rel/nvngx_dlss.dll"
      ),
    },
  ];

  pub fn locate() -> Self {
    Self {
      resources: PackagedRenderResources::locate(None),
    }
  }
}

impl RenderResources for GameRenderResources {
  fn read_bundled(&self, path: &str) -> XrfResult<Vec<u8>> {
    self.resources.read_bundled(path)
  }

  fn locate_bundled(&self, path: &str) -> Option<PathBuf> {
    match Self::LIBRARIES.iter().find(|library| library.packaged == path) {
      Some(library) => library.locate(),
      None => self.resources.locate_bundled(path),
    }
  }
}
