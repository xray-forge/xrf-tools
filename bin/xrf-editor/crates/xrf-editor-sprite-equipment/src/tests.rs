use std::path::PathBuf;

use bytes::Bytes;
use image::{Rgba, RgbaImage};
use xrf_dds::DdsFile;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionScope, SessionScopes};
use xrf_item::{INVENTORY_ICON_SHEET_REFERENCE, ItemIconSheet};
use xrf_job::ExecutionRequest;
use xrf_sprite::EquipmentSheet;
use xrf_testing::GeneratedResources;
use xrf_vfs::XrayRoots;

use crate::draft::EquipmentSheetDraft;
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
      can_compose: false,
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

/// A draft of one cell in `colour`.
fn draft(colour: Rgba<u8>) -> EquipmentSheetDraft {
  let cell_size: u32 = ItemIconSheet::default().cell_size;

  EquipmentSheetDraft::new(
    SessionId::generate(),
    cell_size,
    cell_size,
    EquipmentSheet {
      image: RgbaImage::from_pixel(cell_size, cell_size, colour),
      pictures: Vec::new(),
    },
  )
  .unwrap()
}

#[test]
fn only_the_inventory_sheet_of_a_tree_can_be_made_from_items() {
  let of_sheet = |sheet: EquipmentSheetSource| EquipmentSpriteOpen {
    sheet,
    ..open_of("equipment.dds")
  };
  let of_asset = |reference: &str| {
    of_sheet(EquipmentSheetSource::Asset {
      reference: reference.into(),
    })
  };

  assert!(of_asset(INVENTORY_ICON_SHEET_REFERENCE).require_items().is_ok());
  assert!(of_asset("ui\\ui_icons_npc").require_items().is_err());
  assert!(open_of("ui_icon_equipment.dds").require_items().is_err());
}

#[test]
fn a_draft_is_written_as_the_file_it_is_named() {
  let directory: PathBuf = GeneratedResources::create_dir("equipment-sheet-draft").unwrap();
  let assets: AssetMountState = AssetMountState::new();
  let draft: EquipmentSheetDraft = draft(Rgba([255, 0, 0, 255]));
  let (texture, picture) = (directory.join("sheet.dds"), directory.join("sheet.png"));

  draft.save(&texture, &assets).unwrap();
  draft.save(&picture, &assets).unwrap();

  assert_eq!(
    DdsFile::read_from_path(&texture)
      .unwrap()
      .decode_rgba(0)
      .unwrap()
      .get_pixel(0, 0),
    &Rgba([255, 0, 0, 255])
  );
  assert_eq!(xrf_fs::read(&picture).unwrap(), draft.preview);
  assert!(draft.save(&directory.join("sheet.tga"), &assets).is_err());
}
