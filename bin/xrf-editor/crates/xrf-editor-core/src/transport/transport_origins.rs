use tauri::Config;

/// Page origins allowed to fetch from the transport: only the application's.
#[derive(Clone, Debug)]
pub(crate) struct TransportOrigins {
  origins: Vec<String>,
}

impl TransportOrigins {
  /// Origins of a bundled build's page: WebView2's virtual host over both schemes, and the custom scheme of the other
  /// platforms.
  pub(crate) const BUNDLED: [&'static str; 3] =
    ["http://tauri.localhost", "https://tauri.localhost", "tauri://localhost"];

  pub(crate) fn new(origins: Vec<String>) -> Self {
    Self { origins }
  }

  /// Returns the bundled origins, with the dev server's in a development build.
  pub(crate) fn of_config(config: &Config) -> Self {
    let development: Option<String> = config
      .build
      .dev_url
      .as_ref()
      .filter(|_| tauri::is_dev())
      .map(|url| url.origin().ascii_serialization());

    Self::new(
      development
        .into_iter()
        .chain(Self::BUNDLED.iter().map(|origin| (*origin).to_string()))
        .collect(),
    )
  }

  pub(crate) fn allows(&self, origin: &str) -> bool {
    self.origins.iter().any(|allowed| allowed == origin)
  }

  pub(crate) fn list(&self) -> &[String] {
    &self.origins
  }
}
