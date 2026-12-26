//! Tests of saves against projects that changed or closed, and of the format guard.

use std::path::PathBuf;

use xrf_collections::HashMap;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::{SessionDerived, SessionId, SessionScopes};
use xrf_testing::GeneratedResources;
use xrf_translation::{
  TranslationEdit, TranslationProjectDescriptor, TranslationProjectMode, TranslationSourceReader, TranslationVariant,
};
use xrf_vfs::{XrayChangeSet, XrayMountMode, XrayRevision, XrayRoots, XraySearch, XrayTransaction};

use crate::format::TranslationFormatGuard;
use crate::project::{TranslationProjectRead, TranslationProjects};
use crate::save::{TranslationSaveOutcome, TranslationSavePlan};

const PREFIX: &str = "translations";

const FILE: &str = "st_test.json";

const OTHER_FILE: &str = "st_other.json";

const ID: &str = "st_test";
const LANGUAGE: &str = "eng";

fn fixture() -> (AssetMountState, TranslationProjects) {
  let assets: AssetMountState = AssetMountState::new();
  let state: TranslationProjects = TranslationProjects::new("translations project", &SessionScopes::default())
    .with_derivation(&assets, TranslationProjectRead::derive);

  (assets, state)
}

fn write_project(name: &str, value: &str) -> TauriResult<XrayRoots> {
  for file in [FILE, OTHER_FILE] {
    GeneratedResources::write(
      &format!("{name}/{PREFIX}/{file}"),
      format!(r#"{{"{ID}":{{"{LANGUAGE}":"{value}"}}}}"#),
    )
    .map_err(|error| error.to_string())?;
  }

  Ok(XrayRoots::one(GeneratedResources::path(name), XrayMountMode::Directory))
}

fn entry_in(descriptor: &TranslationProjectDescriptor, file: &str) -> String {
  descriptor.files[file].entries[ID][LANGUAGE]
    .as_ref()
    .expect("the fixture entry to carry its language")
    .to_single_line()
}

fn entry_of(descriptor: &TranslationProjectDescriptor) -> String {
  entry_in(descriptor, FILE)
}

fn value_on_disk(roots: &XrayRoots, file: &str) -> TauriResult<String> {
  Ok(entry_in(&TranslationSourceReader::read(roots, PREFIX)?, file))
}

fn value_in_state(state: &TranslationProjects) -> TauriResult<Option<String>> {
  Ok(state.list_opened().first().map(|project| entry_of(project)))
}

fn open_project(assets: &AssetMountState, state: &TranslationProjects, roots: &XrayRoots) -> TauriResult<()> {
  let id = SessionId::generate();
  let search: XraySearch = assets.search_fresh(roots)?;
  let revision: XrayRevision = search.get_vfs().get_revision();
  let read: SessionDerived<TranslationProjectDescriptor> =
    TranslationProjectRead::read(search, roots, TranslationProjectMode::Source, PREFIX)?;
  let held: Vec<SessionId> = state.list_opened().iter().map(|project| project.session_id).collect();

  state.begin_fixture_open(id)?.commit_fixture(read, revision)?;
  state.close(&held);

  Ok(())
}

fn edits(files: &[&str], value: &str) -> HashMap<String, HashMap<String, Vec<TranslationEdit>>> {
  files
    .iter()
    .map(|file| {
      let languages: HashMap<String, Vec<TranslationEdit>> = HashMap::from([(
        String::from(LANGUAGE),
        vec![TranslationEdit::Set {
          id: String::from(ID),
          value: TranslationVariant::String(String::from(value)),
        }],
      )]);

      (String::from(*file), languages)
    })
    .collect()
}

fn current_id(state: &TranslationProjects) -> SessionId {
  state.list_opened()[0].session_id
}

fn finish_save(
  assets: &AssetMountState,
  state: &TranslationProjects,
  plan: &TranslationSavePlan,
  file: &str,
  value: &str,
) -> TauriResult<TranslationSaveOutcome> {
  let changes: XrayChangeSet = plan.write(assets, &edits(&[file], value))?;

  plan.settle(state, &changes)
}

fn commit_theirs(assets: &AssetMountState, roots: &XrayRoots, file: &str) -> TauriResult<()> {
  let search: XraySearch = assets.search(roots)?;

  assets.commit(&XrayTransaction::new(&search).with_write(
    &format!("{PREFIX}\\{file}"),
    format!(r#"{{"{ID}":{{"{LANGUAGE}":"theirs"}}}}"#),
  )?)?;

  Ok(())
}

#[test]
fn a_save_answers_the_project_as_its_commit_left_it() -> TauriResult<()> {
  let (assets, state) = fixture();
  let roots: XrayRoots = write_project("translations_state/committed", "before")?;

  open_project(&assets, &state, &roots)?;

  match TranslationSavePlan::save(&state, &assets, current_id(&state), &edits(&[FILE], "after"))? {
    TranslationSaveOutcome::Saved { project } => {
      assert_eq!(entry_of(&project), "after");
      assert_eq!(project.revision, assets.get_vfs().get_revision());
    }
    TranslationSaveOutcome::Stale => panic!("a save of the open project is not stale"),
  }

  assert_eq!(value_on_disk(&roots, FILE)?, "after");
  assert_eq!(value_in_state(&state)?.as_deref(), Some("after"));

  Ok(())
}

#[test]
fn a_project_opened_during_a_save_stays_the_open_one() -> TauriResult<()> {
  let (assets, state) = fixture();
  let first: XrayRoots = write_project("translations_state/replaced/first", "first")?;
  let second: XrayRoots = write_project("translations_state/replaced/second", "second")?;

  open_project(&assets, &state, &first)?;

  // The save of the first project pauses here.
  let plan: TranslationSavePlan = TranslationSavePlan::begin(&state, current_id(&state))?;

  open_project(&assets, &state, &second)?;

  // It resumes and writes the project it began in.
  assert!(matches!(
    finish_save(&assets, &state, &plan, FILE, "first edited")?,
    TranslationSaveOutcome::Stale
  ));

  // The edits are in the first project, and the project opened meanwhile is still the open one.
  assert_eq!(value_on_disk(&first, FILE)?, "first edited");
  assert_eq!(value_on_disk(&second, FILE)?, "second");
  assert_eq!(value_in_state(&state)?.as_deref(), Some("second"));

  Ok(())
}

#[test]
fn a_close_during_a_save_is_not_undone_by_it() -> TauriResult<()> {
  let (assets, state) = fixture();
  let roots: XrayRoots = write_project("translations_state/closed", "before")?;

  open_project(&assets, &state, &roots)?;

  let plan: TranslationSavePlan = TranslationSavePlan::begin(&state, current_id(&state))?;

  state.close(&[current_id(&state)]);

  assert!(matches!(
    finish_save(&assets, &state, &plan, FILE, "after")?,
    TranslationSaveOutcome::Stale
  ));
  assert_eq!(value_on_disk(&roots, FILE)?, "after");
  assert!(value_in_state(&state)?.is_none(), "a closed project stays closed");

  Ok(())
}

#[test]
fn reopening_the_same_project_is_still_a_different_session() -> TauriResult<()> {
  let (assets, state) = fixture();
  let roots: XrayRoots = write_project("translations_state/reopened", "before")?;

  open_project(&assets, &state, &roots)?;

  let plan: TranslationSavePlan = TranslationSavePlan::begin(&state, current_id(&state))?;

  // The same tree read again: every field of the descriptor matches, but it is a new opening, so the earlier save is
  // stale.
  open_project(&assets, &state, &roots)?;

  assert!(matches!(
    finish_save(&assets, &state, &plan, FILE, "after")?,
    TranslationSaveOutcome::Stale
  ));

  Ok(())
}

#[test]
fn a_save_refuses_a_file_that_changed_since_its_project_read_it() -> TauriResult<()> {
  let (assets, state) = fixture();
  let roots: XrayRoots = write_project("translations_state/moved", "before")?;

  open_project(&assets, &state, &roots)?;

  let plan: TranslationSavePlan = TranslationSavePlan::begin(&state, current_id(&state))?;

  // Another commit changes the file after the plan's project read it.
  commit_theirs(&assets, &roots, FILE)?;

  let error: String = plan
    .write(&assets, &edits(&[FILE], "mine"))
    .expect_err("what the save writes moved");

  assert!(error.contains("stale"), "{error}");
  assert_eq!(value_on_disk(&roots, FILE)?, "theirs");
  assert_eq!(
    value_in_state(&state)?.as_deref(),
    Some("theirs"),
    "the open project read the change again"
  );

  Ok(())
}

#[test]
fn saving_one_file_does_not_stand_in_the_way_of_another() -> TauriResult<()> {
  let (assets, state) = fixture();
  let roots: XrayRoots = write_project("translations_state/two_files", "before")?;

  open_project(&assets, &state, &roots)?;

  // Both saves are planned against the project as it opened, as two saves sent together are.
  let first: TranslationSavePlan = TranslationSavePlan::begin(&state, current_id(&state))?;
  let other: TranslationSavePlan = TranslationSavePlan::begin(&state, current_id(&state))?;

  assert!(matches!(
    finish_save(&assets, &state, &first, FILE, "first")?,
    TranslationSaveOutcome::Saved { .. }
  ));

  match finish_save(&assets, &state, &other, OTHER_FILE, "other")? {
    TranslationSaveOutcome::Saved { project } => {
      assert_eq!(entry_in(&project, FILE), "first");
      assert_eq!(entry_in(&project, OTHER_FILE), "other");
    }
    TranslationSaveOutcome::Stale => panic!("the project is still the open one"),
  }

  Ok(())
}

#[test]
fn a_save_writes_every_file_or_none_where_one_moved() -> TauriResult<()> {
  let (assets, state) = fixture();
  let roots: XrayRoots = write_project("translations_state/every_file", "before")?;

  open_project(&assets, &state, &roots)?;

  let saved = TranslationSavePlan::save(&state, &assets, current_id(&state), &edits(&[FILE, OTHER_FILE], "mine"))?;

  assert!(matches!(saved, TranslationSaveOutcome::Saved { .. }));
  assert_eq!(value_on_disk(&roots, FILE)?, "mine");
  assert_eq!(value_on_disk(&roots, OTHER_FILE)?, "mine");

  let plan: TranslationSavePlan = TranslationSavePlan::begin(&state, current_id(&state))?;

  commit_theirs(&assets, &roots, OTHER_FILE)?;

  let error: String = plan
    .write(&assets, &edits(&[FILE, OTHER_FILE], "again"))
    .expect_err("one file the save writes moved");

  assert!(error.contains("stale"), "{error}");
  assert_eq!(
    value_on_disk(&roots, FILE)?,
    "mine",
    "nothing is written where one file is refused"
  );
  assert_eq!(value_on_disk(&roots, OTHER_FILE)?, "theirs");

  Ok(())
}

#[test]
fn a_save_needs_an_open_project_holding_every_file() -> TauriResult<()> {
  let (assets, state) = fixture();
  let roots: XrayRoots = write_project("translations_state/absent", "before")?;

  assert!(TranslationSavePlan::begin(&state, SessionId::generate()).is_err());

  open_project(&assets, &state, &roots)?;

  let error: String = TranslationSavePlan::save(
    &state,
    &assets,
    current_id(&state),
    &edits(&[FILE, "st_missing.json"], "after"),
  )
  .expect_err("the project holds no such file");

  assert!(
    error.contains("'st_missing.json' is not part of the project"),
    "{error}"
  );
  assert_eq!(value_on_disk(&roots, FILE)?, "before");

  Ok(())
}

#[test]
fn formatting_is_refused_while_a_project_is_open_over_the_same_tree() -> TauriResult<()> {
  let (assets, state) = fixture();
  let roots: XrayRoots = write_project("translations_state/open_session", "before")?;
  let root: PathBuf = roots.roots[0].path.clone();

  TranslationFormatGuard::require_none_over(&state, &root)?;

  open_project(&assets, &state, &roots)?;

  // Both the root and the subtree with the sources are refused, since the editor holds buffers over both.
  let error: String = TranslationFormatGuard::require_none_over(&state, &root)
    .expect_err("an open project to refuse a format over its own root");

  assert!(error.contains("Close the open translations project"), "{error}");
  assert!(
    TranslationFormatGuard::require_none_over(&state, &root.join(PREFIX)).is_err(),
    "a subtree of the open root is reached by the same rewrite"
  );

  // A sibling tree whose name starts the same is not beneath the open one.
  let sibling: XrayRoots = write_project("translations_state/open_session_other", "before")?;

  TranslationFormatGuard::require_none_over(&state, &sibling.roots[0].path)?;

  state.close(&[current_id(&state)]);
  TranslationFormatGuard::require_none_over(&state, &root)?;

  Ok(())
}
