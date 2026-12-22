use std::path::{Path, PathBuf};
use std::sync::Arc;

use bytes::Bytes;
use image::{Rgba, RgbaImage};
use xrf_dds::{DdsEncoding, DdsFile, DdsMipChain, DdsMipmaps, DdsPng, Quality};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetSource};
use xrf_editor_core::content::{ContentHold, ContentId, ContentStore};
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionScope, SessionScopes};
use xrf_icon_renderer::{IconQuality, IconRenderConfig, IconView, ItemRenders, ItemTree};
use xrf_item::{INVENTORY_ICON_SHEET_REFERENCE, ItemIconSheet, ItemPlaceChange};
use xrf_job::ExecutionRequest;
use xrf_math::Rect;
use xrf_sprite::{
  EquipmentItemPicture, EquipmentSheet, EquipmentSheetEntry, EquipmentSheetMoves, EquipmentSheetPicture,
  EquipmentSheetSize, EquipmentSheetSlot, EquipmentSlotClaim, EquipmentSlotEdits, EquipmentSprite, SheetSlotContent,
  SlotKeptReason,
};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayInputRecord, XrayLogicalPath, XrayMountMode, XrayRoot, XrayRoots, XraySearch, XrayTransaction};

use crate::draft::{EquipmentCachedEntry, EquipmentSheetDraft, EquipmentSlotCache};
use crate::items::EquipmentItemsSaved;
use crate::request::{SpriteEquipmentSaveAsRequest, SpriteEquipmentSaveRequest};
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
      size: EquipmentSheetSize { columns: 20, rows: 20 },
      can_compose: false,
    },
    preview: Bytes::from_static(bytes),
    record: XrayInputRecord::new(),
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

/// A draft of one cell in `colour` on a sheet of two, laid as `edits` say: in the first cell, else where they lay it.
fn draft(colour: Rgba<u8>, edits: EquipmentSlotEdits) -> EquipmentSheetDraft {
  draft_in(&ContentStore::new(ContentStore::BUDGET), colour, edits)
}

/// The same, its images held in `store`.
fn draft_in(store: &ContentStore, colour: Rgba<u8>, edits: EquipmentSlotEdits) -> EquipmentSheetDraft {
  let cell_size: u32 = ItemIconSheet::default().cell_size;
  let cells: Rect<u32> = edits.place_of("wpn_pm", Rect::new(0, 0, 1, 1));

  EquipmentSheetDraft::new(
    store,
    SessionId::generate(),
    cell_size,
    EquipmentSheet {
      density: cell_size,
      ground: Arc::new(RgbaImage::new(cell_size * 2, cell_size)),
      entries: vec![EquipmentSheetEntry {
        picture: EquipmentSheetPicture {
          cells,
          sections: Vec::new(),
          content: SheetSlotContent::Kept {
            reason: SlotKeptReason::Disputed,
            is_blank: false,
          },
        },
        image: Arc::new(RgbaImage::from_pixel(cell_size, cell_size, colour)),
      }],
    },
    edits,
  )
  .unwrap()
}

/// The top left pixel of the image `id` names in `draft`.
fn read_corner(draft: &EquipmentSheetDraft, id: ContentId) -> Rgba<u8> {
  image::load_from_memory(&draft.read_image(id).unwrap())
    .unwrap()
    .to_rgba8()
    .get_pixel(0, 0)
    .to_owned()
}

#[test]
fn drafts_serve_their_images_by_their_bytes_each_held_once() {
  let store: ContentStore = ContentStore::new(ContentStore::BUDGET);
  let red: EquipmentSheetDraft = draft_in(&store, Rgba([255, 0, 0, 255]), EquipmentSlotEdits::default());
  let held: u64 = store.get_held_bytes();
  let again: EquipmentSheetDraft = draft_in(&store, Rgba([255, 0, 0, 255]), EquipmentSlotEdits::default());
  let blue: EquipmentSheetDraft = draft_in(&store, Rgba([0, 0, 255, 255]), EquipmentSlotEdits::default());

  assert_eq!(read_corner(&red, red.metadata.ground_id), Rgba([0; 4]));
  assert_eq!(
    read_corner(&red, red.metadata.entries[0].image_id),
    Rgba([255, 0, 0, 255])
  );
  assert_eq!(again.metadata.entries[0].image_id, red.metadata.entries[0].image_id);
  assert_eq!(blue.metadata.ground_id, red.metadata.ground_id);
  assert_ne!(blue.metadata.entries[0].image_id, red.metadata.entries[0].image_id);
  assert!(red.read_image(blue.metadata.entries[0].image_id).is_err());

  drop(blue);

  assert_eq!(store.get_held_bytes(), held, "the same images are held once");

  drop((red, again));

  assert_eq!(store.get_held_bytes(), 0, "no image is held once no draft shows it");
}

#[test]
fn a_draft_serves_an_image_the_store_let_go_encoded_again() {
  // Over budget with any image, so the store lets each go as it is put.
  let draft: EquipmentSheetDraft = draft_in(
    &ContentStore::new(0),
    Rgba([255, 0, 0, 255]),
    EquipmentSlotEdits::default(),
  );

  assert_eq!(
    read_corner(&draft, draft.metadata.entries[0].image_id),
    Rgba([255, 0, 0, 255])
  );
  assert_eq!(read_corner(&draft, draft.metadata.ground_id), Rgba([0; 4]));
}

#[test]
fn a_slot_composed_before_is_found_while_its_items_are_drawn_alike_and_its_image_held() {
  let (_, open) = sheet_tree("slot-cache");
  let tree: ItemTree = open.read_items(&AssetMountState::new()).unwrap();
  let store: ContentStore = ContentStore::new(ContentStore::BUDGET);
  let cache: Arc<EquipmentSlotCache> = EquipmentSlotCache::new(&store);
  let slots: Vec<EquipmentSheetSlot<'_>> =
    EquipmentSheetSlot::list(&tree.configs.ltx, &tree.list.items, &EquipmentSlotEdits::default());
  let bread: &EquipmentSheetSlot<'_> = slots
    .iter()
    .find(|it| it.items.iter().any(|item| item.section == "bread"))
    .unwrap();
  let as_configured: ItemRenders<'_> = ItemRenders::new(&tree, IconQuality::default());
  let mut drawn_otherwise: ItemRenders<'_> = ItemRenders::new(&tree, IconQuality::default());
  let red: RgbaImage = RgbaImage::from_pixel(1, 1, Rgba([255, 0, 0, 255]));
  let drafted: ContentHold = store.hold();
  let image: ContentId = drafted.put(Arc::from(DdsPng::encode(&red).unwrap().bytes)).unwrap();
  let picture: EquipmentSheetPicture = EquipmentSheetPicture {
    cells: bread.cells,
    sections: bread.list_sections(),
    content: SheetSlotContent::Kept {
      reason: SlotKeptReason::Unpictured,
      is_blank: false,
    },
  };

  drawn_otherwise.insert(bread.items[0], IconRenderConfig::from(IconView::BLADE));
  cache.insert(bread, &as_configured, &picture, image);
  drop(drafted);

  assert!(
    cache.find(bread, &drawn_otherwise).is_none(),
    "drawn otherwise, it is composed again"
  );

  let moved: EquipmentSheetSlot<'_> = EquipmentSheetSlot {
    cells: Rect::new(2, 0, 1, 1),
    ..bread.clone()
  };
  let found: EquipmentCachedEntry = cache.find(&moved, &as_configured).expect("held once its draft went");

  assert_eq!(found.image, image);
  assert_eq!(found.entry.picture.cells, moved.cells, "laid where the slot now lies");
  assert_eq!(found.entry.image.get_pixel(0, 0), &Rgba([255, 0, 0, 255]));

  drop(cache);

  assert_eq!(store.get_held_bytes(), 0);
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
fn a_draft_is_encoded_as_the_file_it_is_named_only_with_its_items_laid_as_it_was_drawn() {
  let sprites: [EquipmentSprite; 1] = [EquipmentSprite {
    section: String::from("wpn_pm"),
    claim: EquipmentSlotClaim::Declared,
    custom_icon: None,
    origin: None,
    cells: Rect::new(0, 0, 1, 1),
  }];
  let moved: Vec<ItemPlaceChange> = vec![ItemPlaceChange {
    section: String::from("wpn_pm"),
    read: Rect::new(0, 0, 1, 1),
    place: Rect::new(1, 0, 1, 1),
  }];
  let red: Rgba<u8> = Rgba([255, 0, 0, 255]);
  let laid: EquipmentSheetDraft = draft(red, EquipmentSlotEdits::default());
  let placed: EquipmentSheetDraft = draft(
    red,
    EquipmentSlotEdits {
      places: moved.clone(),
      ..EquipmentSlotEdits::default()
    },
  );
  let laid_as = |places: &[ItemPlaceChange]| EquipmentSlotEdits {
    places: places.to_vec(),
    ..EquipmentSlotEdits::default()
  };
  let texture = |draft: &EquipmentSheetDraft, places: &[ItemPlaceChange]| {
    DdsFile::read_from_vec(
      draft
        .encode(&sprites, &laid_as(places), &[], Path::new("sheet.dds"))
        .unwrap(),
    )
    .unwrap()
    .decode_rgba(0)
    .unwrap()
  };
  let cell_size: u32 = ItemIconSheet::default().cell_size;

  assert_eq!(texture(&laid, &[]).get_pixel(0, 0), &red);
  assert_eq!(texture(&placed, &moved).get_pixel(0, 0), &Rgba([0; 4]));
  assert_eq!(texture(&placed, &moved).get_pixel(cell_size, 0), &red);
  assert_eq!(
    image::load_from_memory(
      &placed
        .encode(&sprites, &laid_as(&moved), &[], Path::new("sheet.png"))
        .unwrap()
    )
    .unwrap()
    .to_rgba8(),
    texture(&placed, &moved)
  );
  assert!(
    placed
      .encode(&sprites, &laid_as(&[]), &[], Path::new("sheet.dds"))
      .is_err()
  );
  assert!(
    laid
      .encode(&sprites, &laid_as(&moved), &[], Path::new("sheet.dds"))
      .is_err()
  );
  assert!(
    laid
      .encode(&sprites, &laid_as(&[]), &[], Path::new("sheet.tga"))
      .is_err()
  );
}

/// Two items side by side on a sheet three cells wide, red and blue, in a tree of their own.
fn sheet_tree(case: &str) -> (PathBuf, EquipmentSpriteOpen) {
  let cells =
    |column: u32| format!("inv_grid_x = {column}\r\ninv_grid_y = 0\r\ninv_grid_width = 1\r\ninv_grid_height = 1\r\n");
  let system: String = format!("[bread]\r\n{}[vodka]\r\n{}", cells(0), cells(1));
  let root: PathBuf = GeneratedTree::fill(
    &format!("sprite-equipment/save/{case}"),
    &[("configs/system.ltx", &system)],
  )
  .unwrap();
  let cell_size: u32 = ItemIconSheet::default().cell_size;
  let sheet: RgbaImage = RgbaImage::from_fn(3 * cell_size, cell_size, |x, _| match x / cell_size {
    0 => Rgba([255, 0, 0, 255]),
    1 => Rgba([0, 0, 255, 255]),
    _ => Rgba([0; 4]),
  });
  let texture: DdsFile = DdsEncoding::new(EquipmentSheet::FORMAT, Quality::Fast)
    .encode(&DdsMipChain::build(sheet, DdsMipmaps::Disabled).unwrap())
    .unwrap();

  texture
    .write_to_path(&root.join("textures/ui/ui_icon_equipment.dds"))
    .unwrap();

  let open: EquipmentSpriteOpen = EquipmentSpriteOpen {
    roots: XrayRoots::new([XrayRoot::new(root.clone(), XrayMountMode::Directory)]),
    sheet: EquipmentSheetSource::Asset {
      reference: INVENTORY_ICON_SHEET_REFERENCE.into(),
    },
    config: Some(AssetSource::Asset {
      logical_path: String::from("configs\\system.ltx"),
    }),
    is_dltx: false,
  };

  (root, open)
}

/// Saves the sheet laid out as `edits` say.
fn save_edited(
  document: &EquipmentSpriteDocument,
  assets: &AssetMountState,
  edits: EquipmentSlotEdits,
) -> TauriResult<EquipmentItemsSaved> {
  save_painted(document, assets, edits, Vec::new())
}

/// Saves the sheet laid out as `edits` say, with `pictures` pasted over items.
fn save_painted(
  document: &EquipmentSpriteDocument,
  assets: &AssetMountState,
  edits: EquipmentSlotEdits,
  pictures: Vec<EquipmentItemPicture>,
) -> TauriResult<EquipmentItemsSaved> {
  document.save(
    assets,
    &SpriteEquipmentSaveRequest {
      sheet_id: SessionId::generate(),
      draft_id: None,
      renders: Vec::new(),
      edits,
      pastes: Vec::new(),
      sections: Vec::new(),
    },
    None,
    pictures,
  )
}

/// Bread carried from the first cell to the third.
fn save_moving_bread(document: &EquipmentSpriteDocument, assets: &AssetMountState) -> TauriResult<EquipmentItemsSaved> {
  save_edited(
    document,
    assets,
    EquipmentSlotEdits {
      places: vec![ItemPlaceChange {
        section: String::from("bread"),
        read: Rect::new(0, 0, 1, 1),
        place: Rect::new(2, 0, 1, 1),
      }],
      ..EquipmentSlotEdits::default()
    },
  )
}

#[test]
fn a_save_grows_the_sheet_empty_and_shrinks_it_only_off_empty_cells() {
  let (root, open) = sheet_tree("resized");
  let path: PathBuf = root.join("textures/ui/ui_icon_equipment.dds");
  let cell_size: u32 = ItemIconSheet::default().cell_size;
  let resize = |columns: u32, rows: u32| {
    let assets: AssetMountState = AssetMountState::new();
    let document: EquipmentSpriteDocument = EquipmentSpriteDocument::read(&assets, open.clone()).unwrap();
    let edits: EquipmentSlotEdits = EquipmentSlotEdits {
      size: Some(EquipmentSheetSize { columns, rows }),
      ..EquipmentSlotEdits::default()
    };

    save_edited(&document, &assets, edits).map(|_| DdsFile::read_from_path(&path).unwrap().decode_rgba(0).unwrap())
  };

  let read: RgbaImage = DdsFile::read_from_path(&path).unwrap().decode_rgba(0).unwrap();
  let centre = |image: &RgbaImage, column: u32, row: u32| {
    *image.get_pixel(column * cell_size + cell_size / 2, row * cell_size + cell_size / 2)
  };
  let grown: RgbaImage = resize(4, 2).unwrap();

  assert_eq!(grown.dimensions(), (4 * cell_size, 2 * cell_size));
  assert_eq!(centre(&grown, 0, 0), centre(&read, 0, 0));
  assert_eq!(centre(&grown, 1, 0), centre(&read, 1, 0));
  assert_eq!(centre(&grown, 3, 1), Rgba([0; 4]));

  let shrunk: RgbaImage = resize(2, 1).unwrap();

  assert_eq!(shrunk.dimensions(), (2 * cell_size, cell_size));
  assert_eq!(centre(&shrunk, 1, 0), centre(&read, 1, 0));
  assert!(resize(1, 1).unwrap_err().contains("'vodka' would lie off the sheet"));
}

#[test]
fn a_save_paints_a_pasted_picture_where_its_item_lies_and_keeps_the_rest() {
  let (root, open) = sheet_tree("pasted");
  let path: PathBuf = root.join("textures/ui/ui_icon_equipment.dds");
  let cell_size: u32 = ItemIconSheet::default().cell_size;
  let read: RgbaImage = DdsFile::read_from_path(&path).unwrap().decode_rgba(0).unwrap();
  let assets: AssetMountState = AssetMountState::new();
  let document: EquipmentSpriteDocument = EquipmentSpriteDocument::read(&assets, open).unwrap();
  let white: Rgba<u8> = Rgba([255, 255, 255, 255]);
  let picture: EquipmentItemPicture = EquipmentItemPicture {
    section: String::from("vodka"),
    image: Arc::new(RgbaImage::from_pixel(cell_size, cell_size, white)),
  };

  save_painted(&document, &assets, EquipmentSlotEdits::default(), vec![picture]).unwrap();

  let saved: RgbaImage = DdsFile::read_from_path(&path).unwrap().decode_rgba(0).unwrap();
  let centre = |image: &RgbaImage, column: u32| *image.get_pixel(column * cell_size + cell_size / 2, cell_size / 2);

  assert_eq!(centre(&saved, 1), white);
  assert_eq!(centre(&saved, 0), centre(&read, 0));
}

#[test]
fn a_save_writes_a_slot_moved_into_the_sheet_and_the_configs_at_once() {
  let (root, open) = sheet_tree("moved");
  let assets: AssetMountState = AssetMountState::new();
  let saved: EquipmentItemsSaved =
    save_moving_bread(&EquipmentSpriteDocument::read(&assets, open).unwrap(), &assets).unwrap();
  let sheet: RgbaImage = DdsFile::read_from_path(root.join("textures/ui/ui_icon_equipment.dds"))
    .unwrap()
    .decode_rgba(0)
    .unwrap();
  let cell_size: u32 = ItemIconSheet::default().cell_size;

  assert_eq!(
    saved.files.iter().map(XrayLogicalPath::as_str).collect::<Vec<_>>(),
    ["configs\\system.ltx", "textures\\ui\\ui_icon_equipment.dds"]
  );
  assert!(
    xrf_fs::read_to_string(root.join("configs/system.ltx"))
      .unwrap()
      .starts_with("[bread]\r\ninv_grid_x = 2\r\n")
  );
  let middle: u32 = cell_size / 2;

  assert_eq!(sheet.get_pixel(middle, middle), &Rgba([0; 4]));
  assert_eq!(sheet.get_pixel(cell_size + middle, middle), &Rgba([0, 0, 255, 255]));
  assert_eq!(sheet.get_pixel(2 * cell_size + middle, middle), &Rgba([255, 0, 0, 255]));
}

#[test]
fn a_save_is_refused_under_dltx_and_writes_nothing() {
  let (root, open) = sheet_tree("dltx");
  let config: PathBuf = root.join("configs/system.ltx");
  let read: String = xrf_fs::read_to_string(&config).unwrap();
  let assets: AssetMountState = AssetMountState::new();
  let open: EquipmentSpriteOpen = EquipmentSpriteOpen { is_dltx: true, ..open };
  let refusal: String = save_moving_bread(&EquipmentSpriteDocument::read(&assets, open).unwrap(), &assets).unwrap_err();

  assert!(refusal.contains("DLTX"), "{refusal}");
  assert_eq!(xrf_fs::read_to_string(&config).unwrap(), read);
}

#[test]
fn a_save_moving_slots_is_refused_once_the_sheet_changed_since_it_was_opened() {
  let (root, open) = sheet_tree("refused");
  let assets: AssetMountState = AssetMountState::new();
  let document: EquipmentSpriteDocument = EquipmentSpriteDocument::read(&assets, open).unwrap();
  let configs: String = xrf_fs::read_to_string(root.join("configs/system.ltx")).unwrap();
  let changed: DdsFile = DdsEncoding::new(EquipmentSheet::FORMAT, Quality::Fast)
    .encode(&DdsMipChain::build(RgbaImage::new(150, 50), DdsMipmaps::Disabled).unwrap())
    .unwrap();
  let search: XraySearch = assets.search(&document.metadata.open.roots).unwrap();

  // Written by another save of the editor's since the sheet was opened.
  assets
    .commit(
      &XrayTransaction::new(&search)
        .with_write("textures\\ui\\ui_icon_equipment.dds", changed.write_to_bytes().unwrap())
        .unwrap(),
    )
    .unwrap();

  assert!(save_moving_bread(&document, &assets).is_err());
  assert_eq!(
    xrf_fs::read_to_string(root.join("configs/system.ltx")).unwrap(),
    configs
  );
}

#[test]
fn a_save_as_is_refused_over_any_file_the_roots_read_as_the_sheet_and_writes_elsewhere() {
  let (root, mut open) = sheet_tree("save-as");
  let ahead: PathBuf = GeneratedTree::fill("sprite-equipment/save/save-as-ahead", &[("configs/game.ltx", "")]).unwrap();

  open.roots = XrayRoots::new([
    XrayRoot::new(ahead.clone(), XrayMountMode::Directory),
    XrayRoot::new(root.clone(), XrayMountMode::Directory),
  ]);

  let assets: AssetMountState = AssetMountState::new();
  let document: EquipmentSpriteDocument = EquipmentSpriteDocument::read(&assets, open).unwrap();
  let sheet: PathBuf = root.join("textures/ui/ui_icon_equipment.dds");
  let before: Vec<u8> = std::fs::read(&sheet).unwrap();
  let save_as = |path: PathBuf| {
    document.save_as(
      &assets,
      &SpriteEquipmentSaveAsRequest {
        sheet_id: SessionId::generate(),
        draft_id: None,
        edits: EquipmentSlotEdits::default(),
        pastes: Vec::new(),
        path,
      },
      None,
      Vec::new(),
    )
  };

  // Another spelling of either reaches the same file on a disk that ignores case, there yet or not.
  for path in [
    sheet,
    root.join("Textures/UI/UI_Icon_Equipment.DDS"),
    ahead.join("textures/ui/ui_icon_equipment.dds"),
    ahead.join("TEXTURES/ui/Ui_Icon_Equipment.dds"),
  ] {
    let refusal: String = save_as(path.clone()).unwrap_err();

    assert!(refusal.ends_with("Use Save to write over the open sheet"), "{refusal}");
    assert!(!path.exists() || std::fs::read(&path).unwrap() == before);
  }

  let elsewhere: PathBuf = root.join("textures/ui/copy.dds");

  save_as(elsewhere.clone()).unwrap();

  assert_eq!(std::fs::read(&elsewhere).unwrap(), before);
}

/// A slot dropped somewhere, after earlier drops, and why the save refuses it, as the page's check is held to it too.
#[derive(serde::Deserialize)]
struct SlotPlacementCase {
  name: String,
  placed: xrf_collections::BTreeMap<String, Rect<u32>>,
  slot: Vec<String>,
  to: Rect<u32>,
  refusal: Option<SlotRefusal>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct SlotRefusal {
  #[serde(default)]
  off_sheet: bool,
  over: Option<String>,
}

#[derive(serde::Deserialize)]
struct SlotPlacements {
  columns: u32,
  rows: u32,
  sprites: Vec<SlotPlacementSprite>,
  cases: Vec<SlotPlacementCase>,
}

#[derive(serde::Deserialize)]
struct SlotPlacementSprite {
  section: String,
  cells: Rect<u32>,
}

#[test]
fn slot_moves_are_refused_as_the_page_tells_while_dragging() {
  let placements: SlotPlacements = serde_json::from_str(include_str!("fixtures/slot-placements.json")).unwrap();
  let sprites: Vec<EquipmentSprite> = placements
    .sprites
    .iter()
    .map(|it| EquipmentSprite {
      section: it.section.clone(),
      claim: EquipmentSlotClaim::Declared,
      custom_icon: None,
      origin: None,
      cells: it.cells,
    })
    .collect();
  let read = |section: &str| sprites.iter().find(|it| it.section == section).unwrap().cells;

  for case in &placements.cases {
    // The drop first, as the slot dragged is the one a refusal names.
    let changes: Vec<ItemPlaceChange> = case
      .slot
      .iter()
      .map(|section| (section, case.to))
      .chain(
        case
          .placed
          .iter()
          .filter(|(section, _)| !case.slot.contains(section))
          .map(|(section, place)| (section, *place)),
      )
      .map(|(section, place)| ItemPlaceChange {
        section: section.clone(),
        read: read(section),
        place,
      })
      .collect();
    let outcome: Result<(), String> = EquipmentSheetMoves::new(
      &sprites,
      &changes,
      EquipmentSheetSize {
        columns: placements.columns,
        rows: placements.rows,
      },
    )
    .map(|_| ())
    .map_err(|error| error.to_string());

    match &case.refusal {
      None => assert_eq!(outcome, Ok(()), "{}", case.name),
      Some(SlotRefusal { off_sheet: true, .. }) => {
        assert!(
          outcome.unwrap_err().contains("would lie off the sheet"),
          "{}",
          case.name
        );
      }
      Some(SlotRefusal { over, .. }) => {
        let over: &str = over.as_deref().unwrap();

        assert!(
          outcome.unwrap_err().contains(&format!("would lie over '{over}'")),
          "{}",
          case.name
        );
      }
    }
  }
}
