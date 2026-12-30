//! Project assembly from a directory, and its entry points.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use xrf_error::XrfResult;
use xrf_job::{JobHandle, JobOutcome};
use xrf_testing::{GeneratedResources, GeneratedTree};
use xrf_vfs::{
  XrayInputKind, XrayInputRecord, XrayLogicalPath, XrayLookupScope, XrayMountMode, XrayRoots, XraySearch, XrayVfs,
};

use crate::finding::{LtxFinding, LtxFindingKind};
use crate::project::{
  LtxFormatOptions, LtxProject, LtxProjectFormatResult, LtxProjectOptions, LtxProjectVerifyResult, LtxVerifyEvent,
  LtxVerifyOptions,
};

fn create_root(name: &str) -> XrfResult<PathBuf> {
  Ok(GeneratedResources::create_dir(&format!("project/{name}"))?)
}

#[test]
fn a_format_hands_over_only_the_rewrites_and_commits_them_by_default() -> XrfResult {
  let root: PathBuf = create_root("format_rewrites")?;

  xrf_fs::write(root.join("unformatted.ltx"), "[a]\nkey=value\n")?;
  xrf_fs::write(root.join("formatted.ltx"), "[b]\r\nkey = value\r\n")?;

  let project: LtxProject = LtxProject::open_at_path(&root)?;
  let mut handed: Vec<(PathBuf, Vec<u8>)> = Vec::new();
  let result: LtxProjectFormatResult = project.format_all_files_with(LtxFormatOptions::default(), |rewrites| {
    handed = rewrites;

    Ok(())
  })?;

  assert_eq!(
    handed,
    vec![(root.join("unformatted.ltx"), b"[a]\r\nkey = value\r\n".to_vec())]
  );
  assert_eq!((result.total_files, result.invalid_files), (2, 1));
  assert_eq!(
    xrf_fs::read_to_string(root.join("unformatted.ltx"))?,
    "[a]\nkey=value\n",
    "handing over writes nothing"
  );

  project.format_all_files()?;

  assert_eq!(
    xrf_fs::read_to_string(root.join("unformatted.ltx"))?,
    "[a]\r\nkey = value\r\n"
  );
  assert_eq!(
    xrf_fs::read_to_string(root.join("formatted.ltx"))?,
    "[b]\r\nkey = value\r\n"
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn does_not_treat_wildcard_included_files_as_entries() -> XrfResult {
  let root: PathBuf = create_root("wildcard")?;
  let sections: PathBuf = root.join("sections");

  xrf_fs::create_dir_all(&sections)?;
  xrf_fs::write(root.join("root.ltx"), "#include \"sections\\section_*.ltx\"\n")?;
  xrf_fs::write(sections.join("section_first.ltx"), "[first]\n")?;
  xrf_fs::write(sections.join("section_second.ltx"), "[second]\n")?;

  let project: LtxProject = LtxProject::open_at_path(&root)?;

  assert_eq!(project.ltx_file_entries, vec![XrayLogicalPath::new("root.ltx")?]);
  assert_eq!(project.ltx_files.len(), 3, "every config is still listed");

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn does_not_treat_a_named_included_file_as_an_entry() -> XrfResult {
  let root: PathBuf = create_root("named")?;

  xrf_fs::write(root.join("root.ltx"), "#include \"included.ltx\"\n")?;
  xrf_fs::write(root.join("included.ltx"), "[section]\n")?;

  let project: LtxProject = LtxProject::open_at_path(&root)?;

  assert_eq!(project.ltx_file_entries, vec![XrayLogicalPath::new("root.ltx")?]);

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn does_not_treat_a_file_included_after_a_section_as_an_entry() -> XrfResult {
  // The included file inherits from the config that includes it, so read as an entry point it would name an unknown
  // section.
  let root: PathBuf = create_root("trailing")?;

  xrf_fs::write(root.join("root.ltx"), "[base]\nvalue = 1\n\n#include \"child.ltx\"\n")?;
  xrf_fs::write(root.join("child.ltx"), "[child]:base\n")?;

  let project: LtxProject = LtxProject::open_at_path(&root)?;

  assert_eq!(project.ltx_file_entries, vec![XrayLogicalPath::new("root.ltx")?]);

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn renders_a_loose_path_for_a_person_and_reads_it_through_the_project() -> XrfResult {
  // A logical path is stored, and an absolute one is shown.
  let root: PathBuf = create_root("paths")?;

  xrf_fs::write(root.join("root.ltx"), "[section]\nvalue = 1\n")?;

  let project: LtxProject = LtxProject::open_at_path(&root)?;
  let entry: &XrayLogicalPath = project.ltx_file_entries.first().expect("one entry");

  assert_eq!(entry, &XrayLogicalPath::new("root.ltx")?);
  assert_eq!(project.path_of(entry), root.join("root.ltx"));
  assert_eq!(project.physical_path_of(entry), Some(root.join("root.ltx")));
  assert_eq!(
    project.read_resolution(entry)?.ltx.get_from("section", "value"),
    Some("1"),
    "the project reads its own files"
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn places_config_names_in_whichever_scope_the_project_has() -> XrfResult {
  // A bare `system.ltx` resolves in a project over a configs directory but not in one over a game root.
  let root: PathBuf = create_root("scoped")?;
  let configs: PathBuf = root.join("configs");

  xrf_fs::create_dir_all(&configs)?;
  xrf_fs::write(configs.join("system.ltx"), "[section]\nvalue = 1\n")?;

  let at_configs: LtxProject = LtxProject::open_at_path(&configs)?;

  assert_eq!(at_configs.system_ltx_path()?, XrayLogicalPath::new("system.ltx")?);
  assert_eq!(
    at_configs.config_path("environment\\suns.ltx")?,
    XrayLogicalPath::new("environment\\suns.ltx")?
  );

  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &root)?;

  let at_game_root: LtxProject = LtxProject::open_at_search_opt(
    &configs,
    &XraySearch::new(vfs).with_search_path("root", XrayLookupScope::all()),
    Some("configs"),
    Default::default(),
  )?;

  assert_eq!(
    at_game_root.system_ltx_path()?,
    XrayLogicalPath::new("configs\\system.ltx")?
  );
  assert_eq!(
    at_game_root.config_path("environment\\suns.ltx")?,
    XrayLogicalPath::new("configs\\environment\\suns.ltx")?
  );
  assert_eq!(
    at_game_root.system_ltx()?.ltx.get_from("section", "value"),
    Some("1"),
    "the scoped path is the one that reads"
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn an_empty_project_holds_nothing_and_still_answers() -> XrfResult {
  let project: LtxProject = LtxProject::empty(PathBuf::from("C:\\gamedata\\configs"));

  assert!(project.ltx_files.is_empty());
  assert!(project.ltx_file_entries.is_empty());
  assert!(
    project.physical_path_of(&XrayLogicalPath::new("system.ltx")?).is_none(),
    "nothing is mounted, so nothing resolves"
  );

  Ok(())
}

#[test]
fn an_unparseable_config_is_reported_per_entry_rather_than_ending_assembly() -> XrfResult {
  let root: PathBuf = create_root("unparseable")?;

  xrf_fs::write(
    root.join("readable.ltx"),
    "[section]
value = 1
",
  )?;
  xrf_fs::write(
    root.join("broken.ltx"),
    "[unterminated
",
  )?;

  let project: LtxProject = LtxProject::open_at_path(&root)?;

  assert_eq!(project.ltx_files.len(), 2);
  assert!(
    project.ltx_file_entries.contains(&XrayLogicalPath::new("broken.ltx")?),
    "an unreadable config is an entry point, because the verifier has to reach it to say why"
  );

  let result = project.verify_entries()?;

  assert_eq!(result.findings.len(), 1);
  assert_eq!(result.findings[0].kind, LtxFindingKind::Unreadable);
  assert_eq!(result.findings[0].entry, "broken.ltx", "{:?}", result.findings);

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn a_traced_verification_names_each_field_it_checks_and_counts_the_same() -> XrfResult {
  let root: PathBuf = create_root("traced")?;

  xrf_fs::write(root.join("ammo.schema.ltx"), "[$ammo]\ncost = u32\nbox_size = u8\n")?;
  xrf_fs::write(
    root.join("ammo.ltx"),
    "[ammo_9x18]\n$schema = $ammo\ncost = 10\nbox_size = 300\n",
  )?;

  let project: LtxProject = LtxProject::open_at_path(&root)?;
  let heard: Arc<Mutex<Vec<(String, String, String)>>> = Arc::new(Mutex::new(Vec::new()));
  let recorded: Arc<Mutex<Vec<(String, String, String)>>> = Arc::clone(&heard);
  let result = project.verify_entries_opt(LtxVerifyOptions::default().with_listener(Some(Arc::new(
    move |event: &LtxVerifyEvent<'_>| {
      match *event {
        LtxVerifyEvent::FieldChecked {
          entry, section, field, ..
        } => recorded
          .lock()
          .expect("record")
          .push((entry.to_string(), section.to_string(), field.to_string())),
      }
    },
  ))))?;
  let traced: Vec<(String, String, String)> = heard.lock().expect("heard").clone();

  assert_eq!(traced.len(), result.checked_fields);
  assert!(
    traced.contains(&(
      String::from("ammo.ltx"),
      String::from("ammo_9x18"),
      String::from("box_size")
    )),
    "{traced:?}"
  );
  assert_eq!(result.findings.len(), 1, "box_size = 300 does not fit a u8");

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn a_stopped_verification_says_so_and_counts_only_what_it_checked() -> XrfResult {
  let root: PathBuf = GeneratedTree::fill(
    "project/stopped",
    &[
      ("ammo.schema.ltx", "[$ammo]\ncost = u32\n"),
      ("a.ltx", "[a]\n$schema = $ammo\ncost = 1\n"),
      ("b.ltx", "[b]\n$schema = $ammo\ncost = 2\n"),
    ],
  )?;
  let project: LtxProject = LtxProject::open_at_path(&root)?;
  let job: JobHandle = JobHandle::inert();
  let stopping: JobHandle = job.clone();
  let options: LtxVerifyOptions = LtxVerifyOptions::default().with_job(job);
  let midway: LtxProjectVerifyResult = project.verify_entries_opt(
    options
      .clone()
      .with_listener(Some(Arc::new(move |_| stopping.cancel()))),
  )?;

  assert_eq!(midway.outcome, JobOutcome::Cancelled);
  assert_eq!((midway.total_files, midway.total_sections), (1, 1));

  let stopped: LtxProjectVerifyResult = project.verify_entries_opt(options)?;

  assert_eq!(stopped.outcome, JobOutcome::Cancelled);
  assert_eq!((stopped.total_files, stopped.total_sections), (0, 0));

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn a_loop_of_includes_that_nothing_else_reaches_is_reported_once() -> XrfResult {
  let root: PathBuf = GeneratedTree::fill(
    "project/include_loop",
    &[
      ("system.ltx", "#include \"weapons.ltx\"\n[system]\n"),
      (
        "weapons.ltx",
        "#include \"ammo.ltx\"\n#include \"system.ltx\"\n[weapon]\n",
      ),
      ("ammo.ltx", "[ammo]:weapon\n"),
    ],
  )?;
  let project: LtxProject = LtxProject::open_at_path(&root)?;

  assert_eq!(project.ltx_file_entries, vec![XrayLogicalPath::new("system.ltx")?]);

  let findings: Vec<LtxFinding> = project.verify_entries()?.findings;

  assert_eq!(findings.len(), 1, "{findings:?}");
  assert!(
    findings[0]
      .get_located_message()
      .contains("Include cycle: system.ltx -> weapons.ltx -> system.ltx;"),
    "{findings:?}"
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn an_include_of_no_file_is_reported_once_at_the_config_that_writes_it() -> XrfResult {
  let root: PathBuf = GeneratedTree::fill(
    "project/missing_includes",
    &[
      (
        "system.ltx",
        "#include \"parts\\weapons.ltx\"\n#include \"generated.ltx\"\n",
      ),
      (
        "other.ltx",
        "#include \"parts\\weapons.ltx\"\n#include \"empty\\*.ltx\"\n",
      ),
      ("parts/weapons.ltx", "#include \"absent.ltx\"\n[weapon]\na = 1\n"),
      ("generated.ts", "// generates generated.ltx\n"),
    ],
  )?;
  let findings: Vec<LtxFinding> = LtxProject::open_at_path(&root)?.verify_entries()?.findings;

  assert_eq!(
    findings
      .iter()
      .map(|it| (it.kind, it.file.as_deref(), it.get_located_message()))
      .collect::<Vec<(LtxFindingKind, Option<&str>, String)>>(),
    vec![(
      LtxFindingKind::Include,
      Some("parts\\weapons.ltx"),
      String::from("Include 'absent.ltx' resolved to no file")
    )]
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn a_missing_include_written_twice_is_reported_once() -> XrfResult {
  let root: PathBuf = GeneratedTree::fill(
    "project/repeated_missing_include",
    &[("system.ltx", "#include \"absent.ltx\"\n#include \"absent.ltx\"\n")],
  )?;
  let findings: Vec<LtxFinding> = LtxProject::open_at_path(&root)?.verify_entries()?.findings;

  assert_eq!(
    findings
      .iter()
      .filter(|finding| finding.kind == LtxFindingKind::Include)
      .count(),
    1
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn an_include_of_an_ignored_config_is_not_missing() -> XrfResult {
  let root: PathBuf = GeneratedTree::fill(
    "project/ignored_includes",
    &[
      ("system.ltx", "#include \"misc\\items.ltx\"\n#include \"absent.ltx\"\n"),
      ("misc/items.ltx", "[item]\na = 1\n"),
    ],
  )?;
  let search: XraySearch = XrayRoots::one(root.clone(), XrayMountMode::Directory)
    .to_search_plan()?
    .ignoring(&[String::from("misc")])?
    .open_in(XrayVfs::new())?;
  let project: LtxProject = LtxProject::open_at_search_opt(&root, &search, None, LtxProjectOptions::default())?;

  assert_eq!(
    project
      .verify_entries()?
      .findings
      .iter()
      .map(LtxFinding::get_located_message)
      .collect::<Vec<String>>(),
    ["Include 'absent.ltx' resolved to no file"]
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn a_parent_the_engine_has_not_loaded_yet_is_reported() -> XrfResult {
  let root: PathBuf = GeneratedTree::fill(
    "project/late_parents",
    &[
      ("late.ltx", "[child]:parent\n[parent]\na = 1\n"),
      ("ordered.ltx", "[parent]\na = 1\n[child]:Parent\n"),
      ("included_first.ltx", "#include \"parts\\parent.ltx\"\n[child]:parent\n"),
      ("closed.ltx", "[parent]\n[next]\n#include \"parts\\child.ltx\"\n"),
      // `[parent]` is still open where the include stands, so the engine does not have it.
      ("open.ltx", "[parent]\n#include \"parts\\child.ltx\"\n"),
      ("parts/parent.ltx", "[parent]\na = 1\n"),
      ("parts/child.ltx", "[child]:parent\n"),
    ],
  )?;
  let findings: Vec<LtxFinding> = LtxProject::open_at_path(&root)?.verify_entries()?.findings;

  assert!(findings.iter().all(|it| it.kind == LtxFindingKind::Inheritance));
  assert_eq!(
    findings
      .iter()
      .map(|it| (it.entry.as_str(), it.file.as_deref(), it.get_located_message()))
      .collect::<Vec<(&str, Option<&str>, String)>>(),
    vec![
      (
        "late.ltx",
        Some("late.ltx"),
        String::from("[child]: Inherits [parent], which the engine has not loaded yet when it reads [child]")
      ),
      (
        "open.ltx",
        Some("parts\\child.ltx"),
        String::from("[child]: Inherits [parent], which the engine has not loaded yet when it reads [child]")
      ),
    ]
  );

  Ok(())
}

#[test]
fn a_lean_project_lists_nothing_and_still_resolves_system_ltx_with_its_includes_and_inheritance() -> XrfResult {
  let root: PathBuf = create_root("lean")?;
  let configs: PathBuf = root.join("configs");

  xrf_fs::create_dir_all(configs.join("zones"))?;
  xrf_fs::write(
    configs.join("system.ltx"),
    "#include \"zones\\zones.ltx\"\n[campfire]:zone_base\nidle_light = on\n",
  )?;
  xrf_fs::write(
    configs.join("zones").join("zones.ltx"),
    "[zone_base]\nidle_light_range = 8\nidle_light = off\n",
  )?;

  let search: XraySearch = XrayRoots::one(root.clone(), XrayMountMode::Directory)
    .to_search_plan()?
    .open()?;
  let project: LtxProject = LtxProject::open_lean_at_search_opt(&root, &search, Some("configs"), Default::default())?;
  let system = project.system_ltx()?;
  let campfire = system.ltx.section("campfire").expect("the campfire section to resolve");

  assert!(project.ltx_files.is_empty(), "nothing is listed up front");
  assert_eq!(campfire.get("idle_light"), Some("on"));
  assert_eq!(campfire.get("idle_light_range"), Some("8"));

  Ok(())
}

#[test]
fn a_project_over_a_recording_search_records_the_configs_it_resolves() -> XrfResult {
  let root: PathBuf = create_root("recorded")?;
  let configs: PathBuf = root.join("configs");

  xrf_fs::create_dir_all(configs.join("zones"))?;
  xrf_fs::write(
    configs.join("system.ltx"),
    "#include \"zones\\*.ltx\"\n[campfire]:zone_base\n",
  )?;
  xrf_fs::write(
    configs.join("zones").join("zones.ltx"),
    "[zone_base]\nidle_light = off\n",
  )?;
  xrf_fs::write(root.join("unrelated.ltx"), "[unrelated]\n")?;

  let record: XrayInputRecord = XrayInputRecord::new();
  let search: XraySearch = XrayRoots::one(root.clone(), XrayMountMode::Directory)
    .to_search_plan()?
    .open()?
    .with_recording(&record);
  let project: LtxProject = LtxProject::open_lean_at_search_opt(&root, &search, Some("configs"), Default::default())?;

  project.system_ltx()?;

  let mut read: Vec<String> = record
    .list()
    .into_iter()
    .map(|(input, answer)| match input.get_kind() {
      XrayInputKind::File(path) => format!("{} {}", path.as_str(), answer.source.is_some()),
      XrayInputKind::Listing(directory) => {
        format!("listing {}", directory.as_ref().map_or("", XrayLogicalPath::as_str))
      }
    })
    .collect();

  read.sort();

  // The wildcard include lists its directory, and nothing outside `configs` is read.
  assert_eq!(
    read,
    vec![
      "configs\\system.ltx true",
      "configs\\zones\\zones.ltx true",
      "listing configs\\zones",
    ]
  );

  Ok(())
}

#[test]
fn a_project_over_a_search_reads_what_its_search_reaches_within_the_prefix() -> XrfResult {
  let root: PathBuf = create_root("over_search")?;

  xrf_fs::create_dir_all(root.join("configs"))?;
  xrf_fs::write(root.join("configs").join("system.ltx"), "#include \"game.ltx\"\n")?;
  xrf_fs::write(root.join("configs").join("game.ltx"), "[game]\n")?;
  xrf_fs::write(root.join("unrelated.ltx"), "[unrelated]\n")?;

  let search: XraySearch = XrayRoots::one(root.clone(), XrayMountMode::Directory)
    .to_search_plan()?
    .open()?;
  let project: LtxProject = LtxProject::open_at_search_opt(&root, &search, Some("configs"), Default::default())?;

  assert_eq!(
    project.ltx_files,
    vec![
      XrayLogicalPath::new("configs\\game.ltx")?,
      XrayLogicalPath::new("configs\\system.ltx")?
    ]
  );
  assert_eq!(
    project.ltx_file_entries,
    vec![XrayLogicalPath::new("configs\\system.ltx")?]
  );
  assert_eq!(
    project.config_path("game.ltx")?,
    XrayLogicalPath::new("configs\\game.ltx")?
  );

  Ok(())
}
