/// Differences between a committed mirror and a freshly generated one.
pub struct SurfaceDrift {
  pub removed: Vec<String>,
  pub changed: Vec<String>,
  pub added: Vec<String>,
}

impl SurfaceDrift {
  /// Returns whether a committed declaration was removed or changed shape; additions alone do not count.
  pub fn is_breaking(&self) -> bool {
    !self.removed.is_empty() || !self.changed.is_empty()
  }

  /// Returns a failure text naming the command to run and every difference, additions last.
  pub fn describe(&self) -> String {
    let mut report: String = String::from(
      "Committed frontend bindings no longer match the Rust sources.\nRun `cargo make generate-typescript`.\n",
    );

    for (label, entries) in [
      ("Missing from a fresh generation", &self.removed),
      ("Shape changed", &self.changed),
    ] {
      if !entries.is_empty() {
        report.push_str(&format!("\n{label}:\n"));

        for entry in entries {
          report.push_str(&format!("  {entry}\n"));
        }
      }
    }

    if !self.added.is_empty() {
      report.push_str("\nAlso absent from the mirrors, which alone would not fail:\n");

      for entry in &self.added {
        report.push_str(&format!("  {entry}\n"));
      }
    }

    report
  }
}
