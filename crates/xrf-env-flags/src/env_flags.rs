use crate::choice_flag::ChoiceFlag;
use crate::env_flag::EnvFlag;
use crate::env_flag_kind::EnvFlagKind;
use crate::env_flag_reading::EnvFlagReading;
use crate::env_flag_value::EnvFlagValue;
use crate::path_flag::PathFlag;
use crate::switch_flag::SwitchFlag;
use crate::text_flag::TextFlag;

/// Every environment variable the workspace reads, one constant each, listed in [`Self::ALL`].
pub struct EnvFlags;

impl EnvFlags {
  pub const RENDER_BACKEND: ChoiceFlag = ChoiceFlag::new(EnvFlag {
    name: "XRF_RENDER_BACKEND",
    kind: EnvFlagKind::Runtime,
    value: EnvFlagValue::Choice(&["d3d12", "vulkan", "metal"]),
    default: "the API chosen in the settings",
    readers: &["xrf-editor", "xrf-game"],
    condition: None,
    description: "Starts the renderer on this graphics API instead of the one chosen in the settings. If it cannot \
                  start, the renderer falls back to the other APIs of the platform: D3D12 and Vulkan on Windows, Metal \
                  on macOS (experimental).",
  });

  pub const RENDER_RAY_QUERY: SwitchFlag = SwitchFlag::new(EnvFlag {
    name: "XRF_RENDER_RAY_QUERY",
    kind: EnvFlagKind::Runtime,
    value: EnvFlagValue::Switch,
    default: "on when the GPU supports ray queries",
    readers: &["xrf-editor", "xrf-game"],
    condition: None,
    description: "Set it off to stop the renderer using hardware ray queries. Traced effects then use their untraced \
                  versions.",
  });

  pub const EDITOR_EXTENSIONS_DIR: PathFlag = PathFlag::new(EnvFlag {
    name: "XRF_EDITOR_EXTENSIONS_DIR",
    kind: EnvFlagKind::Runtime,
    value: EnvFlagValue::Path,
    default: "`bin/xrf-editor/extensions/unpacked` in the checkout",
    readers: &["xrf-editor"],
    condition: Some("debug builds on Windows"),
    description: "Directory to load unpacked browser extensions into the webview from. Each entry must be a directory \
                  with a `manifest.json`.",
  });

  pub const RUST_LOG: TextFlag = TextFlag::new(EnvFlag {
    name: "RUST_LOG",
    kind: EnvFlagKind::PassThrough,
    value: EnvFlagValue::Text,
    default: "`info` for xrf-editor and xrf-game (`debug` in a debug build), `error` for xrf-cli (`warn` in a debug \
              build), `warn` for xrf-game-mcp, its own records and its log's first line at `info`",
    readers: &["xrf-editor", "xrf-game", "xrf-cli", "xrf-game-mcp"],
    condition: None,
    description: "Log filter in `env_logger` syntax, for example `info,wgpu_hal=warn`.",
  });

  pub const WGPU_VALIDATION: SwitchFlag = Self::wgpu_switch(
    "WGPU_VALIDATION",
    "off",
    "Turns the graphics API's validation layer on or off: the D3D12 debug layer, Vulkan's validation layers. It slows \
     every submit; wgpu's own API checks run either way.",
  );

  pub const WGPU_DEBUG: SwitchFlag = Self::wgpu_switch(
    "WGPU_DEBUG",
    "off",
    "Turns wgpu's debug labels and markers on GPU objects on or off, for graphics debuggers.",
  );

  pub const WGPU_GPU_BASED_VALIDATION: SwitchFlag = Self::wgpu_switch(
    "WGPU_GPU_BASED_VALIDATION",
    "off",
    "Turns on the driver's GPU-based validation. It is much slower and needs `WGPU_VALIDATION` on.",
  );

  pub const WGPU_VALIDATION_INDIRECT_CALL: SwitchFlag = Self::wgpu_switch(
    "WGPU_VALIDATION_INDIRECT_CALL",
    "on in a build with debug assertions, off in a release or profiling build",
    "Turns wgpu's validation of indirect draw and dispatch arguments on or off.",
  );

  pub const WGPU_DISCARD_HAL_LABELS: SwitchFlag = Self::wgpu_switch(
    "WGPU_DISCARD_HAL_LABELS",
    "off",
    "When on, wgpu does not pass labels down to the graphics API's objects.",
  );

  pub const WGPU_ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER: SwitchFlag = Self::wgpu_switch(
    "WGPU_ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER",
    "off",
    "When on, wgpu also offers adapters it does not consider compliant.",
  );

  pub const WGPU_STRICT_WEBGPU_COMPLIANCE: SwitchFlag = Self::wgpu_switch(
    "WGPU_STRICT_WEBGPU_COMPLIANCE",
    "off",
    "When on, wgpu enforces WebGPU's limits strictly.",
  );

  pub const WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: TextFlag = Self::webview2(
    "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
    "Extra Chromium switches for the webview, for example `--auto-open-devtools-for-tabs`.",
  );

  pub const WEBVIEW2_BROWSER_EXECUTABLE_FOLDER: TextFlag = Self::webview2(
    "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER",
    "Directory of a fixed-version WebView2 runtime to use instead of the installed one.",
  );

  pub const WEBVIEW2_RELEASE_CHANNEL_PREFERENCE: TextFlag = Self::webview2(
    "WEBVIEW2_RELEASE_CHANNEL_PREFERENCE",
    "Set it to `1` to prefer the least stable installed Edge channel over the stable runtime.",
  );

  pub const WEBVIEW2_USER_DATA_FOLDER: TextFlag = Self::webview2(
    "WEBVIEW2_USER_DATA_FOLDER",
    "Directory for the webview's profile, instead of the application's default.",
  );

  pub const BUILD_KIND: ChoiceFlag = ChoiceFlag::new(EnvFlag {
    name: "XRF_BUILD_KIND",
    kind: EnvFlagKind::Build,
    value: EnvFlagValue::Choice(&["development", "optimized"]),
    default: "`local`",
    readers: &["xrf-build-info", "xrf-editor"],
    condition: None,
    description: "Kind the build reports itself as, matched exactly. It is a label, not a Cargo profile; CI sets it.",
  });

  pub const BUILD_TIMESTAMP: TextFlag = TextFlag::new(EnvFlag {
    name: "XRF_BUILD_TIMESTAMP",
    kind: EnvFlagKind::Build,
    value: EnvFlagValue::Text,
    default: "the time the build script runs",
    readers: &["xrf-build-info"],
    condition: None,
    description: "Build time the build reports, copied as given (use RFC 3339). An empty value leaves it out.",
  });

  pub const GITHUB_SHA: TextFlag = Self::ci(
    "GITHUB_SHA",
    "the checkout's `HEAD`",
    "Commit the build reports. GitHub Actions sets it.",
  );

  pub const GITHUB_REF_NAME: TextFlag = Self::ci(
    "GITHUB_REF_NAME",
    "the checkout's branch",
    "Branch or tag the build reports. GitHub Actions sets it.",
  );

  pub const GITHUB_RUN_ID: TextFlag = Self::ci(
    "GITHUB_RUN_ID",
    "none, which leaves it out",
    "Workflow run the build reports. GitHub Actions sets it.",
  );

  pub const PACKAGE_NAME: TextFlag = TextFlag::new(EnvFlag {
    name: "PACKAGE_NAME",
    kind: EnvFlagKind::Build,
    value: EnvFlagValue::Text,
    default: "`xrf-cli-<os>-x64` for `package-cli`, `xrf-editor-windows-x64` for `package-editor`, \
              `xrf-game-windows-x64` for `package-game`",
    readers: &[
      "cargo make package-cli",
      "cargo make package-editor",
      "cargo make package-game",
    ],
    condition: None,
    description: "Name of the archive `package-cli`, `package-editor` or `package-game` packs the release CLI, editor \
                  or game into, under `target/package/`. `package-game` packs the symbols into `<name>-symbols`.",
  });

  pub const DLSS_SDK: PathFlag = Self::sdk(
    "DLSS_SDK",
    "`.sdks/dlss`",
    &["xrf-dlss"],
    Some("builds with the `dlss` feature"),
    "Location of NVIDIA's DLSS SDK, for builds with the `dlss` feature.",
  );

  pub const VULKAN_SDK: PathFlag = Self::sdk(
    "VULKAN_SDK",
    "`.sdks/vulkan-headers`",
    &["xrf-dlss"],
    Some("builds with the `dlss` feature"),
    "Location of the Vulkan headers the DLSS bindings are generated against.",
  );

  pub const NVAPI_SDK: PathFlag = Self::sdk(
    "NVAPI_SDK",
    "`.sdks/nvapi`",
    &["xrf-reflex"],
    Some("Windows builds with `xrf-reflex`'s `sdk` feature"),
    "Location of NVIDIA's NVAPI headers, which the Reflex bindings are checked against.",
  );

  pub const LIBCLANG_PATH: PathFlag = Self::sdk(
    "LIBCLANG_PATH",
    "`.sdks/libclang` on Windows; the system's elsewhere",
    &["xrf-dlss", "audionimbus-sys"],
    Some("builds with the `dlss` or `steam-audio` feature"),
    "Location of the libclang that `bindgen` uses to generate the DLSS and Steam Audio bindings.",
  );

  pub const STEAMAUDIO_LIB_DIR: PathFlag = Self::sdk(
    "STEAMAUDIO_LIB_DIR",
    "`.sdks/steam-audio`",
    &["xrf-audio", "audionimbus-sys"],
    Some("builds with the `steam-audio` feature"),
    "Directory of the Steam Audio library to link.",
  );

  pub const SDL3_LIB_DIR: PathFlag = Self::sdk(
    "SDL3_LIB_DIR",
    "`.sdks/sdl3`",
    &["xrf-game-platform"],
    Some("Windows"),
    "Directory of the SDL 3 library to link. Elsewhere pkg-config finds the system's.",
  );

  pub const JOLTC_LIB_DIR: PathFlag = Self::sdk(
    "JOLTC_LIB_DIR",
    "`.sdks/jolt`",
    &["oxijolt-sys"],
    None,
    "Directory of the Jolt physics libraries to link.",
  );

  /// Every variable, in the order of `ENVIRONMENT.md`.
  pub const ALL: &'static [EnvFlag] = &[
    *Self::RENDER_BACKEND.get_flag(),
    *Self::RENDER_RAY_QUERY.get_flag(),
    *Self::EDITOR_EXTENSIONS_DIR.get_flag(),
    *Self::RUST_LOG.get_flag(),
    *Self::WGPU_VALIDATION.get_flag(),
    *Self::WGPU_DEBUG.get_flag(),
    *Self::WGPU_GPU_BASED_VALIDATION.get_flag(),
    *Self::WGPU_VALIDATION_INDIRECT_CALL.get_flag(),
    *Self::WGPU_DISCARD_HAL_LABELS.get_flag(),
    *Self::WGPU_ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER.get_flag(),
    *Self::WGPU_STRICT_WEBGPU_COMPLIANCE.get_flag(),
    *Self::WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS.get_flag(),
    *Self::WEBVIEW2_BROWSER_EXECUTABLE_FOLDER.get_flag(),
    *Self::WEBVIEW2_RELEASE_CHANNEL_PREFERENCE.get_flag(),
    *Self::WEBVIEW2_USER_DATA_FOLDER.get_flag(),
    *Self::BUILD_KIND.get_flag(),
    *Self::BUILD_TIMESTAMP.get_flag(),
    *Self::GITHUB_SHA.get_flag(),
    *Self::GITHUB_REF_NAME.get_flag(),
    *Self::GITHUB_RUN_ID.get_flag(),
    *Self::PACKAGE_NAME.get_flag(),
    *Self::DLSS_SDK.get_flag(),
    *Self::VULKAN_SDK.get_flag(),
    *Self::NVAPI_SDK.get_flag(),
    *Self::LIBCLANG_PATH.get_flag(),
    *Self::STEAMAUDIO_LIB_DIR.get_flag(),
    *Self::SDL3_LIB_DIR.get_flag(),
    *Self::JOLTC_LIB_DIR.get_flag(),
  ];

  /// Returns the state of every variable a running binary reads, set or not, in the order of [`Self::ALL`].
  pub fn list_readings() -> Vec<EnvFlagReading> {
    Self::ALL
      .iter()
      .filter(|flag| flag.kind.is_read_at_run())
      .map(|flag| flag.to_reading())
      .collect()
  }

  /// Returns the variables that the binary `reader` reads at run time.
  pub fn list_read_by(reader: &str) -> Vec<&'static EnvFlag> {
    Self::ALL
      .iter()
      .filter(|flag| flag.kind.is_read_at_run() && flag.readers.contains(&reader))
      .collect()
  }

  /// Declares one of wgpu's instance flags, applied when the GPU instance is created. `default` is wgpu's release-build
  /// value, which every build starts from.
  const fn wgpu_switch(name: &'static str, default: &'static str, description: &'static str) -> SwitchFlag {
    SwitchFlag::new(EnvFlag {
      name,
      kind: EnvFlagKind::Runtime,
      value: EnvFlagValue::Switch,
      default,
      readers: &["xrf-editor", "xrf-game", "xrf-cli"],
      condition: None,
      description,
    })
  }

  /// Declares a variable that GitHub Actions sets and the build records.
  const fn ci(name: &'static str, default: &'static str, description: &'static str) -> TextFlag {
    TextFlag::new(EnvFlag {
      name,
      kind: EnvFlagKind::Build,
      value: EnvFlagValue::Text,
      default,
      readers: &["xrf-build-info"],
      condition: None,
      description,
    })
  }

  /// Declares a variable that the WebView2 runtime reads when the window's webview starts.
  const fn webview2(name: &'static str, description: &'static str) -> TextFlag {
    TextFlag::new(EnvFlag {
      name,
      kind: EnvFlagKind::PassThrough,
      value: EnvFlagValue::Text,
      default: "the runtime's default",
      readers: &["xrf-editor"],
      condition: Some("Windows"),
      description,
    })
  }

  /// Declares a build input that `.cargo/config.toml` points at the fetched SDKs; a value set in the environment wins.
  const fn sdk(
    name: &'static str,
    default: &'static str,
    readers: &'static [&'static str],
    condition: Option<&'static str>,
    description: &'static str,
  ) -> PathFlag {
    PathFlag::new(EnvFlag {
      name,
      kind: EnvFlagKind::Build,
      value: EnvFlagValue::Path,
      default,
      readers,
      condition,
      description,
    })
  }
}
