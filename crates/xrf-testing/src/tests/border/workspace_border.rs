use crate::tests::border::border_exception::BorderException;
use crate::tests::border::crate_border::CrateBorder;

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
    ],
    tools: &[
      "xray-asset-pipeline",
      "xray-gamedata",
      "xray-level-compiler",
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
      "xrf-texture",
    ],
    exceptions: &[
      BorderException {
        name: "xrf-game-ballistics",
        uses: &["xray-gamemtl"],
      },
      BorderException {
        name: "xrf-game-body",
        uses: &["xray-ogf", "xray-skeleton"],
      },
      BorderException {
        name: "xrf-game-collision",
        uses: &["xray-ogf", "xray-skeleton"],
      },
      BorderException {
        name: "xrf-game-movement",
        uses: &["xray-gamemtl"],
      },
      BorderException {
        name: "xrf-game-presentation",
        uses: &["xray-animation-envelope", "xray-anm", "xray-chunk"],
      },
      BorderException {
        name: "xrf-game-server",
        uses: &["xray-chunk", "xray-gamemtl", "xray-level", "xray-sound"],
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
        uses: &["xray-chunk", "xray-ogf"],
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
          "xray-sound",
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
        name: "xrf-material",
        uses: &["xray-chunk", "xray-shaders", "xray-thm"],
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
        uses: &["xray-chunk", "xray-gamemtl", "xray-level", "xray-skeleton"],
      },
      BorderException {
        name: "xrf-renderer",
        uses: &["xray-particles", "xray-spawn"],
      },
      BorderException {
        name: "xrf-renderer-contract",
        uses: &["xray-spawn"],
      },
      BorderException {
        name: "xrf-visual",
        uses: &[
          "xray-chunk",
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
        uses: &[
          "xray-animation-envelope",
          "xray-anm",
          "xray-level",
          "xray-particles",
          "xray-spawn",
        ],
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
        name: "xrf-game-state",
        uses: &["xray-ogf", "xray-skeleton"],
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
        name: "xrf-renderer",
        uses: &["xray-light-anim"],
      },
      BorderException {
        name: "xrf-world",
        uses: &["xray-ogf", "xray-skeleton"],
      },
    ],
  };
}
