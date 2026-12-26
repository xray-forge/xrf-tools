use crate::diagnostics::memory::WebviewProcessKind;

/// Webview process as WebView2 lists it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct WebviewProcess {
  pub kind: WebviewProcessKind,
  pub pid: u32,
}
