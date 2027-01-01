use crate::tests::border::border_exception::BorderException;
use crate::tests::border::crate_border::CrateBorder;
use crate::tests::border::crate_dependency::CrateDependency;
use crate::tests::border::crate_part::CratePart;
use crate::tests::border::workspace_crate::WorkspaceCrate;

const BORDER: CrateBorder = CrateBorder {
  shared: &["xrf-shared"],
  test_support: &["xrf-support"],
  importers: &["xrf-importer"],
  tools: &["xray-tool", "xrf-tool"],
  exceptions: &[BorderException {
    name: "xrf-game",
    uses: &["xray-mesh"],
  }],
  test_exceptions: &[BorderException {
    name: "xrf-game",
    uses: &["xray-spawn"],
  }],
  xray_free: &[BorderException {
    name: "xrf-viewer",
    uses: &["xrf-screen"],
  }],
  parts: &[CratePart {
    name: "xrf-screen",
    users: &["xrf-viewer"],
  }],
};

fn depend(name: &str, kind: Option<&str>, optional: bool) -> CrateDependency {
  CrateDependency {
    name: String::from(name),
    kind: kind.map(String::from),
    optional,
  }
}

/// Every allowed kind of use, with nothing else.
fn list_crates() -> Vec<WorkspaceCrate> {
  [
    ("xrf-shared", vec![depend("xrf-support", Some("dev"), false)]),
    ("xrf-support", vec![depend("xrf-shared", None, false)]),
    (
      "xray-mesh",
      vec![
        depend("serde", None, false),
        depend("xrf-shared", None, false),
        depend("xrf-support", None, true),
        depend("xrf-support", Some("dev"), false),
      ],
    ),
    ("xray-spawn", vec![depend("xray-mesh", None, false)]),
    ("xrf-importer", vec![depend("xray-spawn", None, false)]),
    ("xrf-tool", vec![depend("xray-mesh", None, false)]),
    (
      "xray-tool",
      vec![depend("xray-mesh", None, false), depend("xrf-tool", None, false)],
    ),
    (
      "xrf-game",
      vec![
        depend("xrf-importer", None, false),
        depend("xrf-shared", None, false),
        depend("xray-mesh", None, false),
        depend("xray-mesh", Some("dev"), false),
        depend("xray-spawn", Some("dev"), false),
      ],
    ),
    ("xrf-screen", vec![depend("xrf-game", None, false)]),
    (
      "xrf-viewer",
      vec![
        depend("xrf-screen", None, false),
        depend("xrf-tool", Some("dev"), false),
      ],
    ),
  ]
  .into_iter()
  .map(|(name, dependencies)| WorkspaceCrate {
    name: String::from(name),
    dependencies,
  })
  .collect()
}

fn list_problems_with(user: &str, dependency: CrateDependency) -> Vec<String> {
  let mut crates: Vec<WorkspaceCrate> = list_crates();

  crates
    .iter_mut()
    .find(|it| it.name == user)
    .expect("a crate of the fixture")
    .dependencies
    .push(dependency);

  BORDER.list_problems(&crates)
}

fn list_problems_without(user: &str, used: &str) -> Vec<String> {
  let mut crates: Vec<WorkspaceCrate> = list_crates();

  crates
    .iter_mut()
    .find(|it| it.name == user)
    .expect("a crate of the fixture")
    .dependencies
    .retain(|dependency| dependency.name != used);

  BORDER.list_problems(&crates)
}

#[test]
fn keeps_the_workspace_on_its_sides_of_the_border() {
  let problems: Vec<String> = CrateBorder::WORKSPACE.list_problems(&WorkspaceCrate::list_workspace());

  assert!(
    problems.is_empty(),
    "The crates cross the border, whose lists are in {}/src/tests/border/workspace_border.rs:\n{}",
    env!("CARGO_MANIFEST_DIR"),
    problems.join("\n")
  );
}

#[test]
fn takes_every_use_the_sides_allow() {
  assert_eq!(BORDER.list_problems(&list_crates()), Vec::<String>::new());
}

#[test]
fn refuses_a_use_across_the_border_in_every_table() {
  for (user, used, rule) in [
    ("xray-mesh", "xrf-game", "an X-Ray crate works without XRF"),
    ("xray-mesh", "xray-tool", "an X-Ray crate works without XRF"),
    ("xrf-shared", "xrf-game", "a shared crate knows neither side"),
    ("xrf-shared", "xray-mesh", "a shared crate knows neither side"),
    ("xrf-support", "xrf-game", "test support serves every side"),
    ("xrf-support", "xray-mesh", "test support serves every side"),
  ] {
    for (kind, table) in [
      (None, "[dependencies]"),
      (Some("dev"), "[dev-dependencies]"),
      (Some("build"), "[build-dependencies]"),
    ] {
      for optional in [false, true] {
        let problems: Vec<String> = list_problems_with(user, depend(used, kind, optional));

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
          problems[0].starts_with(&format!("{user} {table} names {used}: {rule}")),
          "{}",
          problems[0]
        );
      }
    }
  }
}

#[test]
fn refuses_test_support_outside_tests() {
  for user in ["xray-spawn", "xrf-shared"] {
    let problems: Vec<String> = list_problems_with(user, depend("xrf-support", None, false));

    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
      problems[0].contains("test support is a dev-dependency"),
      "{}",
      problems[0]
    );
  }
}

#[test]
fn refuses_ours_a_new_use_of_an_x_ray_crate() {
  let mut crates: Vec<WorkspaceCrate> = list_crates();

  crates.push(WorkspaceCrate {
    name: String::from("xrf-new"),
    dependencies: vec![
      depend("xray-mesh", None, false),
      depend("xray-spawn", Some("dev"), false),
    ],
  });

  let problems: Vec<String> = BORDER.list_problems(&crates);

  assert_eq!(problems.len(), 2, "{problems:?}");
  assert!(problems[0].starts_with("xrf-new [dependencies] names xray-mesh: only importers and tools"));
  assert!(problems[1].starts_with("xrf-new [dev-dependencies] names xray-spawn: only importers and tools"));
}

#[test]
fn refuses_a_use_outside_tests_that_only_tests_may_have() {
  let problems: Vec<String> = list_problems_with("xrf-game", depend("xray-spawn", None, false));

  assert_eq!(
    problems,
    [
      "xrf-game [dependencies] names xray-spawn: only importers and tools of X-Ray's files use its crates. Give this \
       crate a type of ours, and fill it in an importer.",
      "xrf-game no longer needs its exception for xray-spawn in its tests alone: remove it.",
    ]
  );
}

#[test]
fn refuses_an_entry_nothing_needs() {
  assert_eq!(
    list_problems_without("xrf-game", "xray-mesh"),
    ["xrf-game no longer needs its exception for xray-mesh outside its tests: remove it."]
  );
  assert_eq!(
    list_problems_without("xrf-game", "xray-spawn"),
    ["xrf-game no longer needs its exception for xray-spawn in its tests alone: remove it."]
  );
  assert_eq!(
    list_problems_without("xrf-tool", "xray-mesh"),
    ["xrf-tool is listed as an importer or a tool, but uses no X-Ray crate: remove it."]
  );
}

#[test]
fn refuses_an_exception_left_with_tests_alone() {
  let mut crates: Vec<WorkspaceCrate> = list_crates();

  for user in &mut crates {
    user
      .dependencies
      .retain(|it| user.name != "xrf-game" || it.name != "xray-mesh" || it.is_dev());
  }

  assert_eq!(
    BORDER.list_problems(&crates),
    ["xrf-game no longer needs its exception for xray-mesh outside its tests: remove it."]
  );
}

#[test]
fn holds_an_x_ray_free_crate_to_the_ways_it_lists() {
  assert_eq!(
    list_problems_with("xrf-viewer", depend("xrf-importer", None, false)),
    ["xrf-viewer is to be free of X-Ray's crates, and reaches one through xrf-importer: give it a type of ours."]
  );
  assert_eq!(
    list_problems_without("xrf-screen", "xrf-game"),
    ["xrf-viewer no longer reaches X-Ray's crates through xrf-screen: remove it from the entry."]
  );
}

#[test]
fn refuses_a_part_of_a_library_to_other_crates() {
  for (kind, table) in [(None, "[dependencies]"), (Some("dev"), "[dev-dependencies]")] {
    assert_eq!(
      list_problems_with("xrf-tool", depend("xrf-screen", kind, false)),
      [format!(
        "xrf-tool {table} names xrf-screen: it is a part of a library, used only by xrf-viewer."
      )]
    );
  }
}

#[test]
fn refuses_a_listed_crate_the_workspace_lacks() {
  let crates: Vec<WorkspaceCrate> = list_crates()
    .into_iter()
    .filter(|it| it.name != "xrf-support")
    .collect();

  assert_eq!(
    BORDER.list_problems(&crates),
    ["xrf-support is listed, but the workspace has no such crate: remove it from the list."]
  );
}
