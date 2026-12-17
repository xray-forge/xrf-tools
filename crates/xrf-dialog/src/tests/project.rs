use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XrayRoots};

use crate::dialog_listed_files::DialogListedFiles;
use crate::project::descriptor::dialog_descriptor::DialogDescriptor;
use crate::project::descriptor::dialog_project_descriptor::DialogProjectDescriptor;
use crate::project::descriptor::dialog_reference_descriptor::DialogReferenceDescriptor;
use crate::project::dialog_project::DialogProject;
use crate::project::dialog_project_file::DialogProjectFile;
use crate::project::dialog_project_layout::DialogProjectLayout;
use crate::project::dialog_project_mode::DialogProjectMode;

const DIALOG: &str = r#"<game_dialogs><dialog id="d" priority="-5"><phrase_list><phrase id="0"><text>key</text></phrase></phrase_list></dialog></game_dialogs>"#;

fn create_root(name: &str) -> XrfResult<PathBuf> {
  Ok(GeneratedResources::create_dir(&format!("project/{name}"))?)
}

/// Lay out a gamedata-shaped tree: dialogs and text both under `configs`.
fn create_gamedata(name: &str) -> XrfResult<PathBuf> {
  let root: PathBuf = create_root(name)?;
  let gameplay: PathBuf = root.join("configs").join("gameplay");
  let text: PathBuf = root.join("configs").join("text").join("rus");

  xrf_fs::create_dir_all(&gameplay)?;
  xrf_fs::create_dir_all(&text)?;
  xrf_fs::write(gameplay.join("dialogs.xml"), DIALOG)?;
  xrf_fs::write(text.join("st_dialogs.xml"), "<string_table/>")?;

  Ok(root)
}

/// Lay out a source-shaped tree: `configs/gameplay` and `translations` as siblings.
fn create_source(name: &str) -> XrfResult<PathBuf> {
  let root: PathBuf = create_root(name)?;
  let gameplay: PathBuf = root.join("configs").join("gameplay");
  let translations: PathBuf = root.join("translations");

  xrf_fs::create_dir_all(&gameplay)?;
  xrf_fs::create_dir_all(&translations)?;
  xrf_fs::write(gameplay.join("dialogs.xml"), DIALOG)?;
  xrf_fs::write(translations.join("st_dialogs.json"), "{}")?;

  Ok(root)
}

/// A loose temp root declares no installation, so name the mode rather than letting Auto search upward.
fn roots(root: &Path) -> XrayRoots {
  XrayRoots::one(root.to_path_buf(), XrayMountMode::Directory)
}

fn open(root: &Path, mode: DialogProjectMode) -> XrfResult<DialogProject> {
  DialogProject::open(&roots(root), &DialogProjectLayout::new(mode))
}

#[test]
fn defaults_both_prefixes_from_the_mode() {
  let gamedata: DialogProjectLayout = DialogProjectLayout::new(DialogProjectMode::Gamedata);
  let source: DialogProjectLayout = DialogProjectLayout::new(DialogProjectMode::Source);

  // The one thing the layouts agree on.
  assert_eq!(gamedata.get_dialogs_prefix(), r"configs\gameplay");
  assert_eq!(source.get_dialogs_prefix(), r"configs\gameplay");

  // And the one they do not.
  assert_eq!(gamedata.get_translations_prefix(), r"configs\text");
  assert_eq!(source.get_translations_prefix(), "translations");
}

#[test]
fn takes_a_prefix_override() {
  // A mod keeping its dialogs somewhere the layout does not predict.
  let layout: DialogProjectLayout = DialogProjectLayout {
    dialogs_prefix: Some(String::from(r"custom\talks")),
    translations_prefix: Some(String::from("strings")),
    ..DialogProjectLayout::new(DialogProjectMode::Gamedata)
  };

  assert_eq!(layout.get_dialogs_prefix(), r"custom\talks");
  assert_eq!(layout.get_translations_prefix(), "strings");
}

#[test]
fn recognises_a_dialog_logical_path_by_its_file_name() -> XrfResult {
  let is_dialog =
    |path: &str| -> XrfResult<bool> { Ok(DialogProject::is_dialog_logical_path(&XrayLogicalPath::new(path)?)) };

  assert!(is_dialog(r"configs\gameplay\dialogs.xml")?);
  assert!(is_dialog(r"configs\gameplay\dialogs_zaton.xml")?);
  assert!(is_dialog("dialogs.xml")?);
  // The path type lower-cases on the way in, so a caller echoing a user's typing still matches.
  assert!(is_dialog(r"CONFIGS\GAMEPLAY\DIALOGS.XML")?);

  // Everything a gameplay directory holds beside the dialogs.
  assert!(!is_dialog(r"configs\gameplay\info_zaton.xml")?);
  assert!(!is_dialog(r"configs\gameplay\npc_profile.xml")?);
  assert!(!is_dialog(r"configs\gameplay\dialogs.ltx")?);
  // Not a directory whose name merely starts the same way.
  assert!(!is_dialog(r"dialogs\something.ltx")?);

  Ok(())
}

#[test]
fn detects_source_from_a_translations_prefix_holding_json() -> XrfResult {
  let root: PathBuf = create_source("detect-source")?;

  assert_eq!(DialogProjectMode::detect(&roots(&root))?, DialogProjectMode::Source);

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn detects_gamedata_for_anything_else() -> XrfResult {
  let gamedata: PathBuf = create_gamedata("detect-gamedata")?;
  let empty: PathBuf = create_root("detect-empty")?;

  assert_eq!(
    DialogProjectMode::detect(&roots(&gamedata))?,
    DialogProjectMode::Gamedata
  );
  // A roots the heuristic cannot make sense of reads as the mode the tooling targets.
  assert_eq!(DialogProjectMode::detect(&roots(&empty))?, DialogProjectMode::Gamedata);

  xrf_fs::remove_dir_all(gamedata)?;
  xrf_fs::remove_dir_all(empty)?;

  Ok(())
}

#[test]
fn opens_a_gamedata_tree_and_indexes_it_by_logical_path() -> XrfResult {
  let root: PathBuf = create_gamedata("open-gamedata")?;
  let project: DialogProject = open(&root, DialogProjectMode::Gamedata)?;

  assert_eq!(project.get_files().len(), 1);
  assert_eq!(project.sum_dialogs(), 1);
  assert_eq!(
    project.get_files()[0].get_logical_path(),
    r"configs\gameplay\dialogs.xml"
  );
  assert!(project.get_findings().is_empty());

  let descriptor: DialogProjectDescriptor = project.describe();

  assert_eq!(descriptor.mode, DialogProjectMode::Gamedata);
  assert_eq!(descriptor.dialogs_prefix, r"configs\gameplay");
  assert_eq!(descriptor.translations_prefix, r"configs\text");

  let file = descriptor
    .files
    .get(r"configs\gameplay\dialogs.xml")
    .expect("the file should be indexed by its logical path");

  assert_eq!(file.encoding, "windows-1251");
  assert_eq!(file.dialogs.len(), 1);
  assert_eq!(file.dialogs[0].id, "d");
  assert_eq!(file.dialogs[0].phrases, 1);
  assert_eq!(file.dialogs[0].priority, Some(-5));

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn opens_the_same_dialogs_in_source_mode_with_a_different_text_prefix() -> XrfResult {
  let root: PathBuf = create_source("open-source")?;
  let descriptor: DialogProjectDescriptor = open(&root, DialogProjectMode::Source)?.describe();

  assert_eq!(descriptor.mode, DialogProjectMode::Source);
  assert_eq!(descriptor.dialogs_prefix, r"configs\gameplay");
  assert_eq!(descriptor.translations_prefix, "translations");
  assert!(descriptor.files.contains_key(r"configs\gameplay\dialogs.xml"));

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn reports_a_loose_tree_as_editable_with_a_physical_path_per_file() -> XrfResult {
  let root: PathBuf = create_gamedata("editable")?;
  let project: DialogProject = open(&root, DialogProjectMode::Gamedata)?;

  assert!(project.is_editable());
  assert!(project.get_files()[0].is_editable());
  assert!(project.get_files()[0].get_physical_path().is_some());
  assert!(project.describe().is_editable);
  assert!(
    project.describe().files[r"configs\gameplay\dialogs.xml"]
      .physical_path
      .is_some()
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn refuses_roots_exposing_no_dialog_files() -> XrfResult {
  // Answering with an empty project would hide that the caller named the wrong place.
  let root: PathBuf = create_root("no-dialog-files")?;
  let gameplay: PathBuf = root.join("configs").join("gameplay");

  xrf_fs::create_dir_all(&gameplay)?;
  xrf_fs::write(gameplay.join("info_zaton.xml"), "<game_information_portions/>")?;

  // Mapped to unit so the assertion does not force `Debug` onto a project holding mounted roots.
  let error = open(&root, DialogProjectMode::Gamedata)
    .map(|_| ())
    .expect_err("roots with no dialogs should be refused");

  assert!(error.to_string().contains("No dialog files under"));

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

/// A dialog file is judged as the engine reads configs: one splicing in a part through `#include` reads there but is
/// not modelled here, and one including a file the tree lacks does not read at all.
#[test]
fn tells_a_file_only_this_reader_cannot_model_from_one_the_engine_refuses() -> XrfResult {
  let root: PathBuf = create_gamedata("including")?;
  let gameplay: PathBuf = root.join("configs").join("gameplay");

  xrf_fs::write(
    gameplay.join("dialogs_including.xml"),
    "<game_dialogs>\n#include \"gameplay\\dialogs_part.xml\"\n</game_dialogs>\n",
  )?;
  xrf_fs::write(gameplay.join("dialogs_part.xml"), "<dialog id=\"spliced\"></dialog>\n")?;
  xrf_fs::write(
    gameplay.join("dialogs_gone_part.xml"),
    "<game_dialogs>\n#include \"gameplay\\gone.xml\"\n</game_dialogs>\n",
  )?;

  let project: DialogProject = open(&root, DialogProjectMode::Gamedata)?;
  let rule = |name: &str| -> Option<&str> {
    project
      .get_findings()
      .iter()
      .find(|finding| {
        finding
          .subject
          .as_deref()
          .is_some_and(|subject| subject.ends_with(name))
      })
      .map(|finding| finding.rule.as_str())
  };

  xrf_fs::remove_dir_all(root)?;

  assert_eq!(rule("dialogs_including.xml"), Some(DialogProject::UNMODELLED_RULE));
  assert_eq!(rule("dialogs_gone_part.xml"), Some(DialogProject::UNREADABLE_RULE));

  Ok(())
}

#[test]
fn opens_despite_one_unreadable_file_and_reports_it() -> XrfResult {
  let root: PathBuf = create_gamedata("partial")?;
  let gameplay: PathBuf = root.join("configs").join("gameplay");

  xrf_fs::write(gameplay.join("dialogs_broken.xml"), "<game_dialogs><dialog id=\"d\">")?;

  let project: DialogProject = open(&root, DialogProjectMode::Gamedata)?;

  // The readable file still opened, which is the point: an editor that refuses the tree over one bad
  // file cannot reach the file you opened it to fix.
  assert_eq!(project.get_files().len(), 1);
  assert_eq!(project.get_findings().len(), 1);
  assert_eq!(project.get_findings()[0].rule, "dialog.unreadable");
  assert_eq!(
    project.get_findings()[0].subject.as_deref(),
    Some(r"configs\gameplay\dialogs_broken.xml")
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

/// The engine reads only the files `[dialogs] files` lists, in list order, whatever the other files are named.
#[test]
fn opens_only_the_listed_dialog_files_in_list_order_and_reports_a_missing_one() -> XrfResult {
  let root: PathBuf = create_gamedata("listed")?;
  let gameplay: PathBuf = root.join("configs").join("gameplay");

  xrf_fs::write(gameplay.join("dialogs_first.xml"), DIALOG)?;
  xrf_fs::write(gameplay.join("dialogs_unlisted.xml"), DIALOG)?;

  let listed: DialogListedFiles = DialogListedFiles {
    dialogs: vec![
      String::from("dialogs_first"),
      String::from("dialogs"),
      String::from("dialogs_gone"),
    ],
    ..DialogListedFiles::default()
  };
  let project: DialogProject = DialogProject::from_listed(
    roots(&root).to_search_plan()?.open()?,
    &roots(&root),
    &DialogProjectLayout::new(DialogProjectMode::Gamedata),
    &listed,
  );

  assert_eq!(
    project
      .get_files()
      .iter()
      .map(DialogProjectFile::get_logical_path)
      .collect::<Vec<&str>>(),
    [r"configs\gameplay\dialogs_first.xml", r"configs\gameplay\dialogs.xml"]
  );
  assert_eq!(project.get_findings().len(), 1);
  assert_eq!(project.get_findings()[0].rule, DialogProject::MISSING_RULE);
  assert_eq!(
    project.get_findings()[0].subject.as_deref(),
    Some(r"configs\gameplay\dialogs_gone.xml")
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn reports_an_off_schema_element_as_a_project_finding() -> XrfResult {
  let root: PathBuf = create_root("schema")?;
  let gameplay: PathBuf = root.join("configs").join("gameplay");

  xrf_fs::create_dir_all(&gameplay)?;
  xrf_fs::write(
    gameplay.join("dialogs.xml"),
    r#"<game_dialogs><dialog id="d"><phrase_list><phrase id="0"><go_back>1</go_back></phrase></phrase_list></dialog></game_dialogs>"#,
  )?;

  let project: DialogProject = open(&root, DialogProjectMode::Gamedata)?;

  assert_eq!(project.get_findings().len(), 1);
  assert_eq!(project.get_findings()[0].rule, "dialog.schema");
  assert!(project.get_findings()[0].message.contains("go_back"));

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn finds_a_file_by_logical_path_regardless_of_case() -> XrfResult {
  // Logical paths are lower case by definition, but a caller echoing a user's typing is not.
  let root: PathBuf = create_gamedata("case")?;
  let project: DialogProject = open(&root, DialogProjectMode::Gamedata)?;

  assert!(project.find_file(r"configs\gameplay\dialogs.xml").is_some());
  assert!(project.find_file(r"CONFIGS\GAMEPLAY\DIALOGS.XML").is_some());
  assert!(project.find_file(r"configs\gameplay\nothing.xml").is_none());

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn describes_one_dialog_addressed_by_file_and_id() -> XrfResult {
  let root: PathBuf = create_gamedata("describe-dialog")?;
  let project: DialogProject = open(&root, DialogProjectMode::Gamedata)?;

  let descriptor: DialogDescriptor = project
    .describe_dialog(r"configs\gameplay\dialogs.xml", "d", None)
    .expect("the fixture declares it");

  assert_eq!(descriptor.id, "d");
  assert_eq!(descriptor.priority, Some(-5));
  assert_eq!(descriptor.phrases.len(), 1);
  assert_eq!(descriptor.phrases[0].text_key.as_deref(), Some("key"));
  // The fixture's string table is empty, so the key has nothing to resolve to. A surface renders the
  // key rather than an empty node, which is why the two are separate fields.
  assert_eq!(descriptor.phrases[0].text, None);

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn echoes_the_projects_own_spelling_of_the_path_not_the_callers() -> XrfResult {
  // Lookup is case-insensitive, so a caller echoing a user's typing still resolves — but answering
  // with that spelling would hand back a key that does not match the index it came from.
  let root: PathBuf = create_gamedata("describe-dialog-case")?;
  let project: DialogProject = open(&root, DialogProjectMode::Gamedata)?;

  let descriptor: DialogDescriptor = project
    .describe_dialog(r"CONFIGS\GAMEPLAY\DIALOGS.XML", "d", None)
    .expect("the lookup ignores case");

  assert_eq!(descriptor.logical_path, r"configs\gameplay\dialogs.xml");

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn answers_nothing_for_an_unknown_file_or_an_unknown_dialog() -> XrfResult {
  let root: PathBuf = create_gamedata("describe-dialog-missing")?;
  let project: DialogProject = open(&root, DialogProjectMode::Gamedata)?;

  assert!(
    project
      .describe_dialog(r"configs\gameplay\nothing.xml", "d", None)
      .is_none()
  );
  assert!(
    project
      .describe_dialog(r"configs\gameplay\dialogs.xml", "nothing", None)
      .is_none()
  );
  // Right id, wrong file: the pair addresses it, not the id alone.
  assert!(project.describe_dialog("", "d", None).is_none());

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn keeps_nested_files_under_their_logical_path() -> XrfResult {
  let root: PathBuf = create_gamedata("nested")?;
  let nested: PathBuf = root.join("configs").join("gameplay").join("extra");

  xrf_fs::create_dir_all(&nested)?;
  xrf_fs::write(nested.join("dialogs_extra.xml"), DIALOG)?;

  let descriptor: DialogProjectDescriptor = open(&root, DialogProjectMode::Gamedata)?.describe();

  assert!(descriptor.files.contains_key(r"configs\gameplay\dialogs.xml"));
  assert!(
    descriptor
      .files
      .contains_key(r"configs\gameplay\extra\dialogs_extra.xml")
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn lists_every_element_a_search_accepts_and_marks_the_entry_conditions_the_engine_skips() -> XrfResult {
  let root: PathBuf = create_gamedata("references")?;

  xrf_fs::write(
    root.join("configs").join("gameplay").join("dialogs_drinks.xml"),
    r#"<game_dialogs>
      <dialog id="drink">
        <has_info>met</has_info>
        <phrase_list>
          <phrase id="0"><text>drink_0</text><has_info>met</has_info><give_info>met</give_info><next>1</next></phrase>
          <phrase id="1"><text>drink_1</text><dont_has_info>met</dont_has_info></phrase>
        </phrase_list>
      </dialog>
      <dialog id="loop">
        <phrase_list>
          <phrase id="0"><text>loop_0</text><has_info>met</has_info><next>1</next></phrase>
          <phrase id="1"><text>loop_1</text><next>0</next></phrase>
        </phrase_list>
      </dialog>
    </game_dialogs>"#,
  )?;

  let project: DialogProject = open(&root, DialogProjectMode::Gamedata)?;
  let references: Vec<DialogReferenceDescriptor> =
    project.list_references(|element| element.get_kind().is_info_portion() && element.get_value() == "met");
  let found: Vec<(&str, Option<&str>, &str, bool)> = references
    .iter()
    .map(|reference| {
      (
        reference.dialog_id.as_str(),
        reference.phrase_id.as_deref(),
        reference.element.name.as_str(),
        reference.is_ignored,
      )
    })
    .collect();

  assert_eq!(
    found,
    vec![
      ("drink", None, "has_info", false),
      // Read only by the dialog's own conditions, never by the phrase: nothing leads back to it.
      ("drink", Some("0"), "has_info", true),
      // Saying the entry phrase still gives what it gives.
      ("drink", Some("0"), "give_info", false),
      ("drink", Some("1"), "dont_has_info", false),
      ("loop", Some("0"), "has_info", false),
    ]
  );
  assert!(
    references
      .iter()
      .all(|reference| reference.logical_path == r"configs\gameplay\dialogs_drinks.xml")
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}
