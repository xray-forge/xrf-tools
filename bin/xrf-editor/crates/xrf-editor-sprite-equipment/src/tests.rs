use bytes::Bytes;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionScope, SessionScopes};
use xrf_item::ItemIconSheet;
use xrf_job::ExecutionRequest;
use xrf_vfs::XrayRoots;

use crate::sprite::{
  EquipmentSheetLocation, EquipmentSheetSource, EquipmentSpriteDocument, EquipmentSpriteDocuments,
  EquipmentSpriteMetadata, EquipmentSpriteOpen,
};

/// An open naming one loose sheet and no configuration.
fn open_of(path: &str) -> EquipmentSpriteOpen {
  EquipmentSpriteOpen {
    roots: XrayRoots::default(),
    sheet: EquipmentSheetSource::File { path: path.into() },
    config: None,
    is_dltx: false,
  }
}

fn document(bytes: &'static [u8]) -> EquipmentSpriteDocument {
  EquipmentSpriteDocument {
    metadata: EquipmentSpriteMetadata {
      open: open_of("equipment.dds"),
      location: EquipmentSheetLocation::of_file("equipment.dds"),
      config_error: None,
      sprites: Vec::new(),
      cell_size: ItemIconSheet::default().cell_size,
    },
    preview: Bytes::from_static(bytes),
  }
}

#[test]
fn a_preview_is_read_from_the_handle_that_holds_it_and_none_closed() {
  let documents: EquipmentSpriteDocuments = EquipmentSpriteDocuments::new("sprite test", &SessionScopes::default());
  let (first, second): (SessionId, SessionId) = (SessionId::generate(), SessionId::generate());

  documents
    .begin_fixture_open(first)
    .unwrap()
    .commit(document(&[1]))
    .unwrap();
  documents
    .begin_fixture_open(second)
    .unwrap()
    .commit(document(&[2]))
    .unwrap();

  assert_eq!(documents.require(first).unwrap().preview, Bytes::from_static(&[1]));
  assert_eq!(documents.require(second).unwrap().preview, Bytes::from_static(&[2]));

  documents.close(&[first]);

  assert!(documents.require(first).is_err(), "a closed sheet serves no picture");
  assert_eq!(documents.require(second).unwrap().preview, Bytes::from_static(&[2]));
}

#[test]
fn a_failed_reload_leaves_the_previous_sheet_and_binds_no_handle() {
  let scopes: SessionScopes = SessionScopes::default();
  let documents: EquipmentSpriteDocuments = EquipmentSpriteDocuments::new("sprite test", &scopes);
  let execution: ExecutionState = ExecutionState::new(ExecutionRequest::Auto).unwrap();
  let tool: SessionScope = SessionScope::new("main", "sprite-equipment-editor");
  let (first, reload): (SessionId, SessionId) = (SessionId::generate(), SessionId::generate());

  scopes.bind(first, tool.clone());
  documents
    .begin_open(first)
    .unwrap()
    .commit(document(&[1, 2, 3]))
    .unwrap();
  scopes.bind(reload, tool.clone());

  // The sheet the open names is gone from disk, the ordinary way a reload fails, and it must leave the open one alone
  // rather than half-replacing it.
  assert!(
    tauri::async_runtime::block_on(EquipmentSpriteDocument::reload(
      &documents,
      &execution,
      &AssetMountState::new(),
      reload,
      first,
    ))
    .is_err()
  );

  let opened = documents.require(first).unwrap();

  assert_eq!(opened.preview, Bytes::from_static(&[1, 2, 3]));
  assert_eq!(opened.metadata.location.path.as_deref(), Some("equipment.dds"));
  assert!(documents.require(reload).is_err());
  assert_eq!(scopes.list(&tool), vec![first], "the given-up reload is unbound");
}
