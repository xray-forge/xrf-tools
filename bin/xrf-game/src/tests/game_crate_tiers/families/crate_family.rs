pub(super) struct CrateFamily {
  pub(super) name: &'static str,
  pub(super) crates: &'static [&'static str],
  pub(super) tiers: &'static [&'static str],
  pub(super) rule: &'static str,
  pub(super) fixes: &'static [&'static str],
}

/// Every tier may name a crate in no family.
pub(super) const FAMILIES: &[CrateFamily] = &[
  CrateFamily {
    name: "transport",
    crates: &["xrf-game-wire"],
    tiers: &["tools", "root"],
    rule: "The game below its tools knows no transport: only tools and the root name the connection's format.",
    fixes: &[
      "keeping the game's own fact and mapping it to the wire's value in a tools crate or the root, as the replay \
       verdict's exit code;",
      "moving the piece that needs the connection into a tools crate.",
    ],
  },
  CrateFamily {
    name: "tree",
    crates: &["xrf-vfs", "xrf-ltx-project", "xrf-level-source", "xrf-session"],
    tiers: &["server", "presentation", "tools", "root"],
    rule: "The game below its server opens no tree: only the server and the tiers above it name a crate that opens \
           one, its configs or a level of it.",
    fixes: &[
      "reading it in the server and handing in what was read, as `GameStartParts`;",
      "asking a source handed in for what is read later, as `ConfigSource`;",
      "moving the piece that opens the tree into the server.",
    ],
  },
];
