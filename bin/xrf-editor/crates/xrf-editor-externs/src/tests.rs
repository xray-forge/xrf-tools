//! Pins what `open_project` does with a scripts project: the externs a readable one answers, and the handle a missing
//! one leaves behind, which is none.

use std::path::{Path, PathBuf};

use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager};
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionScope, SessionScopes};
use xrf_externs::ExternsProject;
use xrf_job::ExecutionRequest;
use xrf_testing::GeneratedResources;

use crate::commands::open_project::externs_open_project;
use crate::plugin::ExternsPlugin;
use crate::project::ExternsProjects;

/// The application as far as the plugin needs it, set up by the plugin itself.
fn application() -> App<MockRuntime> {
  mock_builder()
    .manage(SessionScopes::default())
    .manage(ExecutionState::new(ExecutionRequest::Auto).expect("pool starts"))
    .plugin(ExternsPlugin::init())
    .build(mock_context(noop_assets()))
    .expect("the plugin sets up")
}

/// Opens `root` as the exports tool would, under a handle bound to the tool's scope.
fn open(application: &App<MockRuntime>, tool: &SessionScope, root: &Path) -> (SessionId, Result<(), String>) {
  let session_id: SessionId = SessionId::generate();

  application.state::<SessionScopes>().bind(session_id, tool.clone());

  let opened = tauri::async_runtime::block_on(externs_open_project(
    session_id,
    root.display().to_string(),
    application.state(),
    application.state(),
  ));

  (session_id, opened.map(|_| ()))
}

#[test]
fn a_project_opens_with_every_extern_it_declares() {
  let application: App<MockRuntime> = application();
  let tool: SessionScope = SessionScope::new("main", "exports-explorer");
  let root: PathBuf = GeneratedResources::path("exports/open/declared");
  let source: PathBuf = root.join("src/engine/tasks.ts");

  let _ = xrf_fs::remove_dir_all(&root);

  xrf_fs::create_dir_all(source.parent().expect("a file sits in a directory")).expect("test tree is creatable");
  xrf_fs::write(&source, r#"extern("tasks.run", (count?: number): boolean => true);"#).expect("test file is writable");

  let (session_id, opened) = open(&application, &tool, &root);

  opened.expect("the project opens");

  let project = application
    .state::<ExternsProjects>()
    .require(session_id)
    .expect("the handle holds the project");
  let project: &ExternsProject = &project;

  assert_eq!(project.root, root);
  assert_eq!(
    project
      .declarations
      .iter()
      .map(|declaration| declaration.name.as_str())
      .collect::<Vec<&str>>(),
    vec!["tasks.run"]
  );
}

#[test]
fn a_missing_project_opens_nothing_and_leaves_no_binding() {
  let application: App<MockRuntime> = application();
  let tool: SessionScope = SessionScope::new("main", "exports-explorer");
  let root: PathBuf = GeneratedResources::path("exports/open/missing");

  let _ = xrf_fs::remove_dir_all(&root);

  let (session_id, opened) = open(&application, &tool, &root);

  assert!(opened.is_err(), "a missing project is refused");
  assert!(application.state::<ExternsProjects>().require(session_id).is_err());
  assert!(
    application.state::<SessionScopes>().list(&tool).is_empty(),
    "a failed open leaves no binding behind"
  );
}
