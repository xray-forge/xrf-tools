use crate::tests::border::border_exception::BorderException;
use crate::tests::border::crate_border::CrateBorder;
use crate::tests::border::crate_part::CratePart;

impl CrateBorder {
  /// The workspace's own border. An exception goes once its crate reads a type of ours instead; none is added.
  pub(super) const WORKSPACE: Self = Self {
    shared: &[
      "xrf-bytes",
      "xrf-collections",
      "xrf-dds",
      "xrf-enum-derive",
      "xrf-error",
      "xrf-extension",
      "xrf-fs",
      "xrf-geometry",
      "xrf-hash",
      "xrf-image",
      "xrf-ini",
      "xrf-job",
      "xrf-ltx",
      "xrf-lua",
      "xrf-lz77",
      "xrf-lzo",
      "xrf-math",
      "xrf-profiler",
      "xrf-report",
      "xrf-sound",
      "xrf-text",
      "xrf-units",
    ],
    test_support: &["xrf-bench", "xrf-testing"],
    importers: &[
      "xrf-archive",
      "xrf-game-xray-definition-import",
      "xrf-game-xray-world-import",
      "xrf-material-xray-import",
      "xrf-mesh-xray-import",
      "xrf-model-xray-import",
      "xrf-renderer-xray-import",
      "xrf-skeleton-xray-import",
      "xrf-sound-xray-import",
    ],
    tools: &[
      "xray-asset-pipeline",
      "xray-gamedata",
      "xray-level-compiler",
      "xray-texture-build",
      "xrf-archive-pack",
      "xrf-cli-icon",
      "xrf-cli-xray-gamemtl",
      "xrf-cli-xray-level",
      "xrf-cli-xray-object",
      "xrf-cli-xray-ogf",
      "xrf-cli-xray-omf",
      "xrf-cli-xray-particle",
      "xrf-cli-xray-spawn",
      "xrf-cli-xray-thm",
      "xrf-editor-archives",
      "xrf-editor-levels",
      "xrf-editor-textures",
      "xrf-editor-visuals",
      "xrf-editor-xray-spawn",
    ],
    exceptions: &[
      BorderException {
        name: "xrf-game-ballistics",
        uses: &["xray-gamemtl"],
      },
      BorderException {
        name: "xrf-game-movement",
        uses: &["xray-gamemtl"],
      },
      BorderException {
        name: "xrf-game-presentation",
        uses: &["xray-animation-envelope", "xray-anm"],
      },
      BorderException {
        name: "xrf-game-server",
        uses: &["xray-chunk", "xray-gamemtl", "xray-level"],
      },
      BorderException {
        name: "xrf-game-sound",
        uses: &["xray-gamemtl"],
      },
      BorderException {
        name: "xrf-game-state",
        uses: &["xray-gamemtl", "xray-level"],
      },
      BorderException {
        name: "xrf-icon-renderer",
        uses: &["xray-ogf"],
      },
      BorderException {
        name: "xrf-level-presentation",
        uses: &[
          "xray-anm",
          "xray-chunk",
          "xray-gamemtl",
          "xray-level",
          "xray-light-anim",
          "xray-particles",
          "xray-spawn",
        ],
      },
      BorderException {
        name: "xrf-level-source",
        uses: &[
          "xray-anm",
          "xray-chunk",
          "xray-gamemtl",
          "xray-level",
          "xray-light-anim",
          "xray-ogf",
          "xray-spawn",
        ],
      },
      BorderException {
        name: "xrf-object-visual",
        uses: &["xray-chunk", "xray-editable-object", "xray-object-rawdata", "xray-ogf"],
      },
      BorderException {
        name: "xrf-particles",
        uses: &["xray-particles"],
      },
      BorderException {
        name: "xrf-physics",
        uses: &["xray-chunk", "xray-gamemtl", "xray-level"],
      },
      BorderException {
        name: "xrf-visual",
        uses: &[
          "xray-level",
          "xray-light-anim",
          "xray-ogf",
          "xray-omf",
          "xray-skeleton",
          "xray-spawn",
        ],
      },
      BorderException {
        name: "xrf-world",
        uses: &["xray-animation-envelope", "xray-anm", "xray-particles", "xray-spawn"],
      },
    ],
    test_exceptions: &[
      BorderException {
        name: "xrf-game-ballistics",
        uses: &["xray-level"],
      },
      BorderException {
        name: "xrf-game-movement",
        uses: &["xray-level"],
      },
      BorderException {
        name: "xrf-level-source",
        uses: &["xray-shaders", "xray-thm"],
      },
      BorderException {
        name: "xrf-object-visual",
        uses: &["xray-level", "xray-shaders"],
      },
      BorderException {
        name: "xrf-renderer-features",
        uses: &["xray-light-anim", "xray-particles", "xray-spawn"],
      },
      BorderException {
        name: "xrf-world",
        uses: &["xray-level", "xray-ogf", "xray-skeleton"],
      },
    ],
    xray_free: &[
      BorderException {
        name: "xrf-renderer",
        uses: &["xrf-renderer-contract", "xrf-renderer-features", "xrf-renderer-scene"],
      },
      BorderException {
        name: "xrf-renderer-contract",
        uses: &["xrf-engine-target", "xrf-particles", "xrf-visual"],
      },
      BorderException {
        name: "xrf-renderer-features",
        uses: &[
          "xrf-engine-target",
          "xrf-particles",
          "xrf-renderer-contract",
          "xrf-renderer-scene",
          "xrf-visual",
        ],
      },
      BorderException {
        name: "xrf-renderer-scene",
        uses: &["xrf-particles", "xrf-renderer-contract", "xrf-visual"],
      },
    ],
    parts: &[
      CratePart {
        name: "xrf-renderer-features",
        users: &["xrf-renderer"],
      },
      CratePart {
        name: "xrf-renderer-scene",
        users: &["xrf-renderer", "xrf-renderer-features"],
      },
    ],
  };
}
