/// Settings group, named by the first path segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GameSettingsGroup {
  /// Per-frame rendering (`render.`).
  Render,
  /// View features (`view.`).
  View,
  /// Scene resolution and upscaling (`upscaling.`).
  Upscaling,
  /// World reactions (`world.`).
  World,
  /// Window (`window.`), applied only when it opens.
  Window,
  /// Input (`input.`): mouse sensitivity and bindings.
  Input,
  /// Audio volumes (`audio.`).
  Audio,
  /// Player's screens (`interface.`), read as each is built.
  Interface,
  /// Level preloading (`streaming.`).
  Streaming,
  /// App cache (`cache.`), read only as the game starts.
  Cache,
}

impl GameSettingsGroup {
  /// Returns the group of the setting at `path`; `None` when it names none.
  pub fn of_path(path: &str) -> Option<Self> {
    match path.split('.').next()? {
      "render" => Some(Self::Render),
      "view" => Some(Self::View),
      "upscaling" => Some(Self::Upscaling),
      "world" => Some(Self::World),
      "window" => Some(Self::Window),
      "input" => Some(Self::Input),
      "audio" => Some(Self::Audio),
      "interface" => Some(Self::Interface),
      "streaming" => Some(Self::Streaming),
      "cache" => Some(Self::Cache),
      _ => None,
    }
  }
}
