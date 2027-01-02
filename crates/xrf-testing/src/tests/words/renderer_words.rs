use crate::tests::words::refused_words::RefusedWords;

impl RefusedWords {
  /// The renderer draws any application's content, so its crates name a thing by what it does, never by the game or the
  /// engine it was first drawn for.
  pub(super) const RENDERER: Self = Self {
    words: &[
      "x-ray",
      "xray",
      "engine",
      "vanilla",
      "stalker",
      "anomaly",
      "gamedata",
      "screen space shaders",
      "ssfx",
      "hemi",
      "zaton",
      "pripyat",
      "r__",
      "r2_",
    ],
    allowed: &["unreal engine", "hemispher", "r2_steps"],
  };

  pub(super) const RENDERER_CRATES: &'static [&'static str] = &[
    "xrf-material",
    "xrf-renderer",
    "xrf-renderer-contract",
    "xrf-renderer-core",
    "xrf-renderer-derive",
    "xrf-renderer-features",
    "xrf-renderer-scene",
  ];
}
