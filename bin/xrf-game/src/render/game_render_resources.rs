use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_renderer::RenderResources;
use xrf_renderer_host::PackagedRenderResources;

use crate::directories::game_resource::GameResource;

/// Renderer resources as the game finds them: `resources/renderer` beside a packaged executable, holding the assets and
/// the DXC and DLSS runtimes as the editor's archive does; in development builds the renderer sources and the runtimes
/// where `cargo make fetch-sdks` puts them in the checkout.
pub struct GameRenderResources {
  resources: PackagedRenderResources,
}

/// Native library the renderer names in its resources, and where a development build finds it in the checkout.
struct CheckoutLibrary {
  /// Path the renderer asks for, relative to its resources.
  bundled: &'static str,
  /// Absolute checkout path.
  checkout: &'static str,
}

impl GameRenderResources {
  /// Native libraries a development build takes from the checkout. DLSS loads from its runtime folder, which also holds
  /// the ray reconstruction library.
  const LIBRARIES: [CheckoutLibrary; 2] = [
    CheckoutLibrary {
      bundled: "dxc/dxcompiler.dll",
      checkout: concat!(env!("CARGO_MANIFEST_DIR"), "/../../.sdks/dxc/dxcompiler.dll"),
    },
    CheckoutLibrary {
      bundled: "dlss/nvngx_dlss.dll",
      checkout: concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.sdks/dlss/lib/Windows_x86_64/rel/nvngx_dlss.dll"
      ),
    },
  ];

  pub fn locate() -> Self {
    Self {
      resources: PackagedRenderResources::locate(GameResource::locate_executable_directory().as_deref()),
    }
  }
}

impl RenderResources for GameRenderResources {
  fn read_bundled(&self, path: &str) -> XrfResult<Vec<u8>> {
    self.resources.read_bundled(path)
  }

  fn locate_bundled(&self, path: &str) -> Option<PathBuf> {
    self.resources.locate_bundled(path).or_else(|| {
      Self::LIBRARIES
        .iter()
        .find(|library| library.bundled == path)
        .map(|library| PathBuf::from(library.checkout))
        .filter(|file| file.is_file())
    })
  }
}
