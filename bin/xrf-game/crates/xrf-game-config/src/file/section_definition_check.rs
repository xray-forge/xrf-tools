use xrf_report::Severity;

use crate::file::config_file::ConfigFile;
use crate::issue::config_issue::ConfigIssue;
use crate::issue::config_issues::ConfigIssues;

/// The check that every section objects of one kind are made by has a definition, as a tree whose definitions were
/// never written has none.
#[derive(Clone, Copy, Debug)]
pub struct SectionDefinitionCheck<'a> {
  /// The kind of definition, such as `item`.
  pub kind: &'a str,
  /// What becomes of an object without one, such as `a game makes nothing of it`.
  pub effect: &'a str,
}

impl SectionDefinitionCheck<'_> {
  /// Returns one warning for all the sections of `system` whose `class` `is_kind` takes and `is_defined` does not
  /// know, at the first of them; `None` where every one is defined.
  pub fn run(
    &self,
    system: &ConfigFile,
    is_kind: impl Fn(&str) -> bool,
    is_defined: impl Fn(&str) -> bool,
  ) -> Option<ConfigIssue> {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let sections: Vec<&str> = system
      .get_section_names()
      .filter(|name| {
        system
          .read_section(name, &mut issues)
          .and_then(|section| section.get_text("class").map(&is_kind))
          .unwrap_or(false)
      })
      .collect();
    let undefined: Vec<&str> = sections
      .iter()
      .copied()
      .filter(|section| !is_defined(section))
      .collect();
    let kind: &str = self.kind;

    undefined.first().map(|first| ConfigIssue {
      file: String::from(system.get_path()),
      section: Some(String::from(*first)),
      key: None,
      message: format!(
        "has no {kind} definition, as {} of the {} {kind} sections have none, so {}",
        undefined.len(),
        sections.len(),
        self.effect
      ),
      severity: Severity::Warning,
    })
  }
}
