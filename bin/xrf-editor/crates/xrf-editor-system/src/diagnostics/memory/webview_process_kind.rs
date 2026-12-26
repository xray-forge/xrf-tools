use serde::Serialize;

/// Role of a webview process, as WebView2 names it (`COREWEBVIEW2_PROCESS_KIND`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
  not(windows),
  expect(
    dead_code,
    reason = "only WebView2 names its processes, and the frontend mirrors every kind on each platform"
  )
)]
pub(crate) enum WebviewProcessKind {
  /// Browser process, which owns the others.
  Browser,
  /// Page and its workers, with the script heaps and array buffers.
  Renderer,
  /// GPU driver work of the page: compositing and canvases.
  Gpu,
  /// Service process, such as the network or audio service.
  Utility,
  /// Sandbox helper, which starts the other processes.
  SandboxHelper,
  /// Plugin host, which this application never uses.
  PpapiPlugin,
  /// Plugin broker, which this application never uses.
  PpapiBroker,
  /// Kind this build does not know.
  Other,
}

#[cfg(windows)]
impl From<webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PROCESS_KIND> for WebviewProcessKind {
  fn from(kind: webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PROCESS_KIND) -> Self {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
      COREWEBVIEW2_PROCESS_KIND_BROWSER, COREWEBVIEW2_PROCESS_KIND_GPU, COREWEBVIEW2_PROCESS_KIND_PPAPI_BROKER,
      COREWEBVIEW2_PROCESS_KIND_PPAPI_PLUGIN, COREWEBVIEW2_PROCESS_KIND_RENDERER,
      COREWEBVIEW2_PROCESS_KIND_SANDBOX_HELPER, COREWEBVIEW2_PROCESS_KIND_UTILITY,
    };

    match kind {
      COREWEBVIEW2_PROCESS_KIND_BROWSER => Self::Browser,
      COREWEBVIEW2_PROCESS_KIND_RENDERER => Self::Renderer,
      COREWEBVIEW2_PROCESS_KIND_GPU => Self::Gpu,
      COREWEBVIEW2_PROCESS_KIND_UTILITY => Self::Utility,
      COREWEBVIEW2_PROCESS_KIND_SANDBOX_HELPER => Self::SandboxHelper,
      COREWEBVIEW2_PROCESS_KIND_PPAPI_PLUGIN => Self::PpapiPlugin,
      COREWEBVIEW2_PROCESS_KIND_PPAPI_BROKER => Self::PpapiBroker,
      _ => Self::Other,
    }
  }
}
