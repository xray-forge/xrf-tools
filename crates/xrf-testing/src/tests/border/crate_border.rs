use crate::tests::border::border_exception::BorderException;
use crate::tests::border::crate_dependency::CrateDependency;
use crate::tests::border::crate_part::CratePart;
use crate::tests::border::crate_side::CrateSide;
use crate::tests::border::workspace_crate::WorkspaceCrate;

/// The crates of each side, and those of ours that may use X-Ray's.
pub(super) struct CrateBorder {
  pub(super) shared: &'static [&'static str],
  pub(super) test_support: &'static [&'static str],
  /// Turn X-Ray's files into our own model.
  pub(super) importers: &'static [&'static str],
  /// Work on X-Ray's files for the people who edit, build and check them. One named `xray-*` still counts as ours: it
  /// may use our crates, and no other `xray-*` crate may use it.
  pub(super) tools: &'static [&'static str],
  /// Still use X-Ray's crates in what the game or the editor shows.
  pub(super) exceptions: &'static [BorderException],
  /// Use X-Ray's crates in their tests and benches alone.
  pub(super) test_exceptions: &'static [BorderException],
  /// Are to reach no X-Ray crate at all, and still do through the crates they list.
  pub(super) xray_free: &'static [BorderException],
  /// Are parts of a library whose users name the library alone.
  pub(super) parts: &'static [CratePart],
}

impl CrateBorder {
  /// Lists every dependency that crosses the border, and every entry of the lists that nothing needs any more.
  pub(super) fn list_problems(&self, crates: &[WorkspaceCrate]) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();

    for user in crates {
      for dependency in &user.dependencies {
        if !crates.iter().any(|it| it.name == dependency.name) {
          continue;
        }

        if let Some(part) = self
          .parts
          .iter()
          .find(|it| it.name == dependency.name && !it.users.contains(&user.name.as_str()))
        {
          problems.push(format!(
            "{} {} names {}: it is a part of a library, used only by {}.",
            user.name,
            dependency.get_table(),
            part.name,
            part.users.join(" and ")
          ));
        }

        if let Some(rule) = self.find_broken_rule(&user.name, dependency) {
          problems.push(format!(
            "{} {} names {}: {rule}",
            user.name,
            dependency.get_table(),
            dependency.name
          ));
        }
      }
    }

    problems.extend(self.list_unknown_crates(crates));
    problems.extend(self.list_idle_crates(crates));
    problems.extend(self.list_idle_exceptions(crates));
    problems.extend(self.list_reach_problems(crates));

    problems
  }

  fn find_side(&self, name: &str) -> CrateSide {
    if name.starts_with("xray-") && !self.tools.contains(&name) {
      CrateSide::XRay
    } else if self.shared.contains(&name) {
      CrateSide::Shared
    } else if self.test_support.contains(&name) {
      CrateSide::TestSupport
    } else {
      CrateSide::Ours
    }
  }

  fn find_broken_rule(&self, user: &str, dependency: &CrateDependency) -> Option<&'static str> {
    match (self.find_side(user), self.find_side(&dependency.name)) {
      (CrateSide::XRay, CrateSide::XRay | CrateSide::Shared)
      | (CrateSide::Shared, CrateSide::Shared)
      | (CrateSide::TestSupport, CrateSide::Shared | CrateSide::TestSupport)
      | (CrateSide::Ours, CrateSide::Shared | CrateSide::TestSupport | CrateSide::Ours) => None,
      // An optional one belongs to a `fixtures` feature, which other crates' tests turn on.
      (CrateSide::XRay | CrateSide::Shared, CrateSide::TestSupport) if dependency.is_dev() || dependency.optional => {
        None
      }
      (CrateSide::XRay | CrateSide::Shared, CrateSide::TestSupport) => {
        Some("test support is a dev-dependency, or an optional one of a `fixtures` feature.")
      }
      (CrateSide::XRay, CrateSide::Ours) => {
        Some("an X-Ray crate works without XRF, so it uses only X-Ray's crates and shared ones, in its tests too.")
      }
      (CrateSide::Shared, CrateSide::XRay | CrateSide::Ours) => {
        Some("a shared crate knows neither side, so it uses only shared ones, in its tests too.")
      }
      (CrateSide::TestSupport, CrateSide::XRay | CrateSide::Ours) => {
        Some("test support serves every side, so it uses only shared crates.")
      }
      (CrateSide::Ours, CrateSide::XRay) => {
        let is_allowed: bool = self.is_importer_or_tool(user)
          || Self::is_listed(self.exceptions, user, &dependency.name)
          || (dependency.is_dev() && Self::is_listed(self.test_exceptions, user, &dependency.name));

        (!is_allowed).then_some(
          "only importers and tools of X-Ray's files use its crates. Give this crate a type of ours, and fill it in \
           an importer.",
        )
      }
    }
  }

  fn is_importer_or_tool(&self, name: &str) -> bool {
    self.importers.contains(&name) || self.tools.contains(&name)
  }

  fn is_listed(exceptions: &[BorderException], user: &str, used: &str) -> bool {
    exceptions.iter().any(|it| it.name == user && it.uses.contains(&used))
  }

  fn list_unknown_crates(&self, crates: &[WorkspaceCrate]) -> Vec<String> {
    self
      .shared
      .iter()
      .chain(self.test_support)
      .chain(self.xray_free.iter().map(|it| &it.name))
      .chain(self.parts.iter().map(|it| &it.name))
      .filter(|name| !crates.iter().any(|it| it.name == **name))
      .map(|name| format!("{name} is listed, but the workspace has no such crate: remove it from the list."))
      .collect()
  }

  fn list_idle_crates(&self, crates: &[WorkspaceCrate]) -> Vec<String> {
    self
      .importers
      .iter()
      .chain(self.tools)
      .filter(|name| {
        !crates.iter().any(|it| {
          it.name == **name
            && it
              .dependencies
              .iter()
              .any(|dependency| self.find_side(&dependency.name) == CrateSide::XRay)
        })
      })
      .map(|name| format!("{name} is listed as an importer or a tool, but uses no X-Ray crate: remove it."))
      .collect()
  }

  fn list_idle_exceptions(&self, crates: &[WorkspaceCrate]) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();

    for (exceptions, is_needed, place) in [
      (
        self.exceptions,
        WorkspaceCrate::is_using as fn(&WorkspaceCrate, &str) -> bool,
        "outside its tests",
      ),
      (
        self.test_exceptions,
        WorkspaceCrate::is_testing_with,
        "in its tests alone",
      ),
    ] {
      for exception in exceptions {
        let user: Option<&WorkspaceCrate> = crates.iter().find(|it| it.name == exception.name);

        for used in exception.uses {
          if self.is_importer_or_tool(exception.name) || !user.is_some_and(|it| is_needed(it, used)) {
            problems.push(format!(
              "{} no longer needs its exception for {used} {place}: remove it.",
              exception.name
            ));
          }
        }
      }
    }

    problems
  }

  fn list_reach_problems(&self, crates: &[WorkspaceCrate]) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();

    for entry in self.xray_free {
      let reaching: Vec<&str> = crates
        .iter()
        .filter(|it| it.name == entry.name)
        .flat_map(|it| &it.dependencies)
        .filter(|it| !it.is_dev() && self.find_side(&it.name) != CrateSide::XRay)
        .map(|it| it.name.as_str())
        .filter(|name| self.is_reaching_xray(name, crates))
        .collect();

      for used in reaching.iter().filter(|it| !entry.uses.contains(it)) {
        problems.push(format!(
          "{} is to be free of X-Ray's crates, and reaches one through {used}: give it a type of ours.",
          entry.name
        ));
      }

      for used in entry.uses.iter().filter(|it| !reaching.contains(it)) {
        problems.push(format!(
          "{} no longer reaches X-Ray's crates through {used}: remove it from the entry.",
          entry.name
        ));
      }
    }

    problems
  }

  /// Returns whether `name` is an X-Ray crate, or uses one outside tests, directly or through other crates.
  fn is_reaching_xray(&self, name: &str, crates: &[WorkspaceCrate]) -> bool {
    self.find_side(name) == CrateSide::XRay
      || crates
        .iter()
        .filter(|it| it.name == name)
        .flat_map(|it| &it.dependencies)
        .any(|it| !it.is_dev() && self.is_reaching_xray(&it.name, crates))
  }
}
