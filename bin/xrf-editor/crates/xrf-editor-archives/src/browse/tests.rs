//! Pins a subject's life through the browse commands: a world opened over its roots, read however a reference spells an
//! entry, restored for the tool that opened it, and closed with nothing left bound; a volume set read and extracted
//! under the same spellings a world takes; and a directory extract held to the force rule.

use std::path::PathBuf;
use std::sync::Arc;

use tauri::ipc::Channel;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager};
use uuid::Uuid;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::JobRegistry;
use xrf_editor_core::session::{SessionId, SessionScope, SessionScopes, SessionSnapshot};
use xrf_job::ExecutionRequest;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayMountMode, XrayRoot, XrayRoots};

use crate::browse::commands::close_subject::archives_close_subject;
use crate::browse::commands::extract_directory::archives_extract_directory;
use crate::browse::commands::extract_file::archives_extract_file;
use crate::browse::commands::open_volumes::archives_open_volumes;
use crate::browse::commands::open_world::archives_open_world;
use crate::browse::commands::read_file::archives_read_file;
use crate::browse::{ArchiveSubject, ArchiveSubjects, ArchivesExtractRequest};
use crate::plugin::ArchivesPlugin;
use crate::tests::fixtures;

/// The application as far as the plugin needs it, set up by the plugin itself.
fn application() -> App<MockRuntime> {
  mock_builder()
    .manage(SessionScopes::default())
    .manage(AssetMountState::new())
    .manage(ExecutionState::new(ExecutionRequest::Auto).expect("pool starts"))
    .manage(Arc::new(JobRegistry::new()))
    .plugin(ArchivesPlugin::init())
    .build(mock_context(noop_assets()))
    .expect("the plugin sets up")
}

#[test]
fn a_world_opens_over_its_roots_reads_restores_and_closes() {
  let application: App<MockRuntime> = application();
  let tool: SessionScope = SessionScope::new("main", "archives-explorer");
  let root: PathBuf = fixtures::tree("browse/cycle", &[("configs/system.ltx", b"[system]")]);
  let roots: XrayRoots = XrayRoots::new([XrayRoot::new(root, XrayMountMode::Directory)]);
  let session_id: SessionId = SessionId::generate();

  application.state::<SessionScopes>().bind(session_id, tool.clone());

  let opened: Arc<SessionSnapshot<ArchiveSubject>> = tauri::async_runtime::block_on(archives_open_world(
    session_id,
    roots.clone(),
    application.state(),
    application.state(),
    application.state(),
  ))
  .expect("the world opens");

  let ArchiveSubject::World {
    world,
    roots: opened_over,
  } = &**opened
  else {
    panic!("a game directory opens as a world");
  };

  assert_eq!(opened_over, &roots, "a world answers the roots it was opened over");
  assert_eq!(
    world
      .files
      .iter()
      .map(|entry| entry.name.as_str())
      .collect::<Vec<&str>>(),
    vec!["configs\\system.ltx"]
  );

  // A reference spelled in another case and with forward slashes names the same engine path.
  let read = tauri::async_runtime::block_on(archives_read_file(
    session_id,
    String::from("Configs/System.LTX"),
    application.state(),
    application.state(),
  ))
  .expect("the entry reads");

  assert_eq!(read.content, "[system]");
  assert_eq!((read.session_id, read.revision), (opened.session_id, opened.revision));

  let subjects = application.state::<ArchiveSubjects>();

  assert!(Arc::ptr_eq(
    &subjects.restore(&tool).expect("the tool's subject restores"),
    &opened
  ));

  archives_close_subject(application.state(), vec![session_id]);

  assert!(subjects.require(session_id).is_err());
  assert!(subjects.restore(&tool).is_none());
  assert!(
    application.state::<SessionScopes>().list(&tool).is_empty(),
    "a closed subject leaves no binding behind"
  );
}

#[test]
fn a_volume_set_reads_and_extracts_an_entry_however_a_reference_spells_it() {
  let application: App<MockRuntime> = application();
  let tool: SessionScope = SessionScope::new("main", "archives-explorer");
  let volumes: PathBuf = fixtures::volumes("browse/volumes", &[("configs/system.ltx", b"[system]")]);
  let extracted: PathBuf = GeneratedResources::path("archives/browse/volumes/extracted/system.ltx");
  let session_id: SessionId = SessionId::generate();

  let _ = xrf_fs::remove_file(&extracted);

  application.state::<SessionScopes>().bind(session_id, tool);

  tauri::async_runtime::block_on(archives_open_volumes(
    session_id,
    volumes,
    application.state(),
    application.state(),
  ))
  .expect("the volumes open");

  // The name table lists the entry as authored; a reference in another case and with forward slashes is the same file,
  // as it is in a world.
  let read = tauri::async_runtime::block_on(archives_read_file(
    session_id,
    String::from("Configs/System.LTX"),
    application.state(),
    application.state(),
  ))
  .expect("the entry reads");

  assert_eq!(read.content, "[system]");

  tauri::async_runtime::block_on(archives_extract_file(
    session_id,
    String::from("Configs/System.LTX"),
    extracted.clone(),
    application.state(),
    application.state(),
  ))
  .expect("the entry extracts");

  assert_eq!(
    xrf_fs::read_to_string(&extracted).expect("the extracted file reads"),
    "[system]"
  );

  archives_close_subject(application.state(), vec![session_id]);
}

#[test]
fn a_directory_extract_refuses_a_file_already_there_unless_forced() {
  let application: App<MockRuntime> = application();
  let tool: SessionScope = SessionScope::new("main", "archives-explorer");
  let volumes: PathBuf = fixtures::volumes("browse/refusal", &[("configs/system.ltx", b"[system]")]);
  let destination: PathBuf = GeneratedResources::path("archives/browse/refusal/extracted");
  let existing: PathBuf = destination.join("system.ltx");
  let session_id: SessionId = SessionId::generate();

  let _ = xrf_fs::remove_dir_all(&destination);

  xrf_fs::create_dir_all(existing.parent().expect("a parent")).expect("the destination is made");
  xrf_fs::write(&existing, b"previous").expect("a file is already there");

  application.state::<SessionScopes>().bind(session_id, tool);

  tauri::async_runtime::block_on(archives_open_volumes(
    session_id,
    volumes,
    application.state(),
    application.state(),
  ))
  .expect("the volumes open");

  let extract = |is_forced: bool| {
    tauri::async_runtime::block_on(archives_extract_directory(
      application.state(),
      application.state(),
      application.state(),
      ArchivesExtractRequest {
        session_id,
        prefix: String::from("configs"),
        destination: destination.clone(),
        is_forced,
      },
      Uuid::new_v4(),
      Channel::new(|_| Ok(())),
    ))
  };

  let refused: String = extract(false).expect_err("unforced, a file already there is refused");

  assert!(refused.contains("force it to replace them"), "{refused}");
  assert_eq!(xrf_fs::read(&existing).expect("still there"), b"previous");

  extract(true).expect("forced, it replaces the file");

  assert_eq!(xrf_fs::read(&existing).expect("replaced"), b"[system]");

  archives_close_subject(application.state(), vec![session_id]);
}
