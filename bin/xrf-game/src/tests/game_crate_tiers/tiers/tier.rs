/// A tier's row: the tiers its crates may name, the rule it keeps, the fixes for an edge it refuses, best first, and
/// whether its crates build with no window.
pub(crate) struct Tier {
  pub(crate) name: &'static str,
  pub(super) names: &'static [&'static str],
  pub(super) rule: &'static str,
  pub(super) fixes: &'static [&'static str],
  pub(crate) headless: bool,
}

/// The tiers, each a row; a new tier is one more.
pub(crate) const TIERS: &[Tier] = &[
  Tier {
    name: "foundation",
    names: &["foundation"],
    rule: "A foundation crate names only foundation crates.",
    fixes: &[
      "moving what it needs into a foundation crate;",
      "declaring the crate in the tier of what it names, once it is no longer foundation.",
    ],
    headless: true,
  },
  Tier {
    name: "vocabulary",
    names: &["foundation"],
    rule: "A vocabulary crate names foundation crates, never another vocabulary crate.",
    fixes: &[
      "moving what both share into a foundation crate;",
      "merging the two crates, if they always change together.",
    ],
    headless: true,
  },
  Tier {
    name: "system",
    names: &["foundation", "vocabulary"],
    rule: "A system names foundation and vocabulary crates, never another system or a behaviour crate.",
    fixes: &[
      "rows or messages in `xrf-game-contract`;",
      "a small trait the calling crate owns and the state answers, as `HolderInventory`;",
      "merging the two crates, if they always change together.",
    ],
    headless: true,
  },
  Tier {
    name: "behaviour",
    names: &["foundation", "vocabulary", "system"],
    rule: "A behaviour crate names foundation, vocabulary and system crates, never another behaviour crate or the \
           state.",
    fixes: &[
      "taking the stores it reads and writes from the state's step, as `AttackController`;",
      "rows or messages in `xrf-game-contract`;",
      "merging the two crates, if they always change together.",
    ],
    headless: true,
  },
  Tier {
    name: "composition",
    names: &["foundation", "vocabulary", "system", "behaviour"],
    rule: "The composition names foundation, vocabulary, system and behaviour crates, never the server, \
           presentation, tools or the root.",
    fixes: &[
      "moving what both read into a vocabulary or foundation crate;",
      "having the server, presentation, tools or the root read the state, never the state them.",
    ],
    headless: true,
  },
  Tier {
    name: "server",
    names: &[
      "foundation",
      "vocabulary",
      "system",
      "behaviour",
      "composition",
      "server",
    ],
    rule: "A server crate names the composition, the tiers below it and server crates, never presentation, tools \
           or the root.",
    fixes: &[
      "moving what it needs into a server crate, if it names no window;",
      "having presentation hand it in through a type the server crate owns.",
    ],
    headless: true,
  },
  Tier {
    name: "presentation",
    names: &[
      "foundation",
      "vocabulary",
      "system",
      "behaviour",
      "composition",
      "server",
      "presentation",
    ],
    rule: "A presentation crate names the simulation's crates and presentation crates, never tools or the root.",
    fixes: &[
      "moving what both use into a presentation crate;",
      "having the root hand it in through a type the presentation crate owns.",
    ],
    headless: false,
  },
  Tier {
    name: "tools",
    names: &[
      "foundation",
      "vocabulary",
      "system",
      "behaviour",
      "composition",
      "server",
      "presentation",
      "tools",
    ],
    rule: "A tools crate names every tier but the root.",
    fixes: &[
      "moving what it needs from the root into a crate of a tier it names;",
      "having the root hand it in through a type the tools crate owns.",
    ],
    headless: false,
  },
  Tier {
    name: "root",
    names: &[
      "foundation",
      "vocabulary",
      "system",
      "behaviour",
      "composition",
      "server",
      "presentation",
      "tools",
      "root",
    ],
    rule: "The root names every tier.",
    fixes: &[],
    headless: false,
  },
];

/// The manifest table declaring a crate's tier, under the key `tier`.
pub(super) const TIER_TABLE: &str = "[package.metadata.xrf]";

impl Tier {
  pub(crate) fn find(name: &str) -> Option<&'static Self> {
    TIERS.iter().find(|tier| tier.name == name)
  }

  /// Every tier's name, in the table's order, as a message lists them.
  pub(super) fn list_names() -> String {
    TIERS.iter().map(|tier| tier.name).collect::<Vec<&str>>().join(", ")
  }
}
