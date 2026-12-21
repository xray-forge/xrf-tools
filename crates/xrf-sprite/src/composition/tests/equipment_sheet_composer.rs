use std::path::{Path, PathBuf};
use std::sync::Arc;

use image::{Rgba, RgbaImage};
use xrf_dds::ImageFormat;
use xrf_error::{XrfError, XrfResult};
use xrf_item::{Item, ItemIconSheet, ItemPlaceChange};
use xrf_job::JobHandle;
use xrf_ltx::Ltx;
use xrf_math::Rect;
use xrf_testing::GeneratedResources;
use xrf_texture::ImageFileWriter;
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch, XrayVfsHost};

use crate::composition::tests::fixtures::{read_items, read_ltx};
use crate::composition::{
  EquipmentSheet, EquipmentSheetComposer, EquipmentSheetEntry, EquipmentSheetPicture, EquipmentSheetSlot,
  EquipmentSlotEdits, ItemIconPictures, SheetSlotContent, ShownPictureSource, SlotKeptReason,
};

const FILE: Rgba<u8> = Rgba([255, 0, 0, 255]);
const BAKED: Rgba<u8> = Rgba([0, 255, 0, 255]);
const DRAWN: Rgba<u8> = Rgba([0, 0, 255, 255]);
const PAINTED: Rgba<u8> = Rgba([255, 255, 255, 255]);

/// Pixels a cell of the sheet held spans.
const CELL: u32 = 8;

const ITEMS: &[(&str, &str, u32, &str)] = &[
  ("own", "II_MEDKI", 0, "inv_icon = ui\\own"),
  ("baked", "II_MEDKI", 1, ""),
  ("drawn", "II_MEDKI", 2, ""),
  ("hollow", "II_MEDKI", 3, ""),
  ("kept", "II_MEDKI", 4, "inv_icon_render = none"),
  // Past the sheet held, so nothing of it is kept.
  ("far", "II_MEDKI", 7, "inv_icon_render = none"),
];

/// A tree whose sheet is six painted cells, the last claimed by no item, with a picture of `own` and of `baked`.
fn open_tree(name: &str) -> XraySearch {
  let root: PathBuf = GeneratedResources::create_dir(&format!("equipment-sheet/{name}")).expect("a tree");
  let write = |path: &str, width: u32, colour: Rgba<u8>| {
    let path: PathBuf = root.join("textures/ui").join(path);

    xrf_fs::create_dir_all(path.parent().unwrap_or(Path::new(""))).expect("its directory");
    ImageFileWriter::write_dds(
      &path,
      &RgbaImage::from_pixel(width, CELL, colour),
      ImageFormat::Rgba8Unorm,
      ImageFileWriter::UI_MIPMAPS,
    )
    .expect("a texture");
  };

  write("ui_icon_equipment.dds", CELL * 6, PAINTED);
  write("own.dds", CELL, FILE);
  write("item_icons/baked.dds", CELL, BAKED);

  XrayVfsHost::default()
    .search(&XrayRoots::from_paths([root], XrayMountMode::Directory))
    .expect("the tree opens")
}

/// The sheet of [`ITEMS`] at `density` as `job`, `hollow` failing as `failure` says.
fn compose(name: &str, density: u32, job: JobHandle, failure: fn(&str) -> XrfError) -> XrfResult<EquipmentSheet> {
  compose_edited(name, density, job, failure, &EquipmentSlotEdits::default())
}

/// As [`compose`], with `edits` laying the items.
fn compose_edited(
  name: &str,
  density: u32,
  job: JobHandle,
  failure: fn(&str) -> XrfError,
  edits: &EquipmentSlotEdits,
) -> XrfResult<EquipmentSheet> {
  let ltx: Ltx = read_ltx(ITEMS);
  let items: Vec<Item> = read_items(&ltx);

  EquipmentSheetComposer {
    pictures: ItemIconPictures::new(open_tree(name), ItemIconSheet { cell_size: CELL }),
    density,
    job,
  }
  .compose(
    &EquipmentSheetSlot::list(&ltx, &items, edits),
    &|item| {
      (item.section == "drawn" || item.section == "hollow")
        .then(|| item.visual.clone())
        .flatten()
    },
    &mut |item| match item.section.as_str() {
      "drawn" => Ok(RgbaImage::from_pixel(density, density, DRAWN)),
      _ => Err(failure("it shows nothing")),
    },
  )
}

#[test]
fn gives_each_slot_its_item_s_picture_and_keeps_the_rest_of_the_sheet() {
  for density in [CELL, CELL * 2] {
    let sheet: EquipmentSheet = compose(&format!("pictures-{density}"), density, JobHandle::default(), |text| {
      XrfError::invalid(text)
    })
    .expect("a sheet");

    let image: RgbaImage = sheet.flatten().expect("an image");

    assert_eq!(image.dimensions(), (density * 8, density));
    assert_eq!(
      (0..8)
        .map(|column| *image.get_pixel(column * density + density / 2, density / 2))
        .collect::<Vec<_>>(),
      [
        FILE,
        BAKED,
        DRAWN,
        PAINTED,
        PAINTED,
        PAINTED,
        Rgba([0; 4]),
        Rgba([0; 4])
      ]
    );
    let shown = |section: &str, source: ShownPictureSource| SheetSlotContent::Shown {
      section: String::from(section),
      source,
      unlike: Vec::new(),
      is_picked: false,
    };
    let kept = |reason: SlotKeptReason, is_blank: bool| SheetSlotContent::Kept { reason, is_blank };

    assert_eq!(
      sheet
        .entries
        .into_iter()
        .map(|entry| entry.picture.content)
        .collect::<Vec<_>>(),
      [
        shown("own", ShownPictureSource::File),
        shown("baked", ShownPictureSource::Rendered),
        shown("drawn", ShownPictureSource::Model),
        kept(
          SlotKeptReason::Failed {
            section: String::from("hollow"),
            error: XrfError::invalid("it shows nothing").to_string(),
          },
          false
        ),
        kept(SlotKeptReason::Unpictured, false),
        kept(SlotKeptReason::Unpictured, true),
      ]
    );
  }
}

#[test]
fn lays_a_slot_where_it_is_placed_with_what_its_old_cells_showed_kept() {
  let place = |section: &str, from: u32, to: u32| ItemPlaceChange {
    section: String::from(section),
    read: Rect::new(from, 0, 1, 1),
    place: Rect::new(to, 0, 1, 1),
  };
  let edits: EquipmentSlotEdits = EquipmentSlotEdits {
    places: vec![place("drawn", 2, 5), place("kept", 4, 6)],
    ..EquipmentSlotEdits::default()
  };
  let image: RgbaImage = compose_edited(
    "placed",
    CELL,
    JobHandle::default(),
    |text| XrfError::invalid(text),
    &edits,
  )
  .and_then(|sheet| sheet.flatten())
  .expect("an image");

  assert_eq!(
    (0..8)
      .map(|column| *image.get_pixel(column * CELL + CELL / 2, CELL / 2))
      .collect::<Vec<_>>(),
    [
      FILE,
      BAKED,
      Rgba([0; 4]),
      PAINTED,
      Rgba([0; 4]),
      DRAWN,
      PAINTED,
      Rgba([0; 4])
    ]
  );
}

#[test]
fn composes_a_slot_alone_and_lays_it_elsewhere_as_it_is() {
  let ltx: Ltx = read_ltx(ITEMS);
  let items: Vec<Item> = read_items(&ltx);
  let slots: Vec<EquipmentSheetSlot<'_>> = EquipmentSheetSlot::list(&ltx, &items, &EquipmentSlotEdits::default());
  let slot: &EquipmentSheetSlot<'_> = slots
    .iter()
    .find(|slot| slot.items.iter().any(|item| item.section == "drawn"))
    .expect("its slot");
  let entry: EquipmentSheetEntry = EquipmentSheetComposer {
    pictures: ItemIconPictures::new(open_tree("again"), ItemIconSheet { cell_size: CELL }),
    density: CELL,
    job: JobHandle::default(),
  }
  .compose_entry(slot, &|item| item.visual.clone(), &mut |_| {
    Ok(RgbaImage::from_pixel(CELL, CELL, BAKED))
  })
  .expect("its entry");
  let laid: EquipmentSheetEntry = entry.laid_in(Rect::new(6, 0, 1, 1));

  assert!(entry.image.pixels().all(|pixel| *pixel == BAKED));
  assert!(entry.is_composed_as(slot));
  assert!(!entry.is_composed_as(&slots[0]));
  assert_eq!(laid.picture.cells, Rect::new(6, 0, 1, 1));
  assert!(Arc::ptr_eq(&laid.image, &entry.image));
}

#[test]
fn lays_a_kept_picture_under_a_new_one_it_shares_cells_with() {
  let entry = |colour: Rgba<u8>, content: SheetSlotContent, x: u32| EquipmentSheetEntry {
    picture: EquipmentSheetPicture {
      cells: Rect::new(x, 0, 2, 1),
      sections: Vec::new(),
      content,
    },
    image: Arc::new(RgbaImage::from_pixel(2, 1, colour)),
  };
  let sheet: EquipmentSheet = EquipmentSheet {
    density: 1,
    ground: Arc::new(RgbaImage::new(3, 1)),
    entries: vec![
      entry(
        DRAWN,
        SheetSlotContent::Shown {
          section: String::from("drawn"),
          source: ShownPictureSource::Model,
          unlike: Vec::new(),
          is_picked: false,
        },
        0,
      ),
      entry(
        PAINTED,
        SheetSlotContent::Kept {
          reason: SlotKeptReason::Disputed,
          is_blank: false,
        },
        1,
      ),
    ],
  };

  assert_eq!(
    sheet.flatten().expect("an image").pixels().copied().collect::<Vec<_>>(),
    [DRAWN, DRAWN, PAINTED]
  );
}

#[test]
fn stops_where_what_draws_the_models_fails() {
  assert!(matches!(
    compose("internal", CELL, JobHandle::default(), |text| XrfError::internal(text)),
    Err(XrfError::Internal { .. })
  ));
}

#[test]
fn stops_once_it_is_cancelled() {
  let job: JobHandle = JobHandle::inert();

  job.cancel();

  assert!(matches!(
    compose("cancelled", CELL, job, |text| XrfError::invalid(text)),
    Err(XrfError::Cancelled { .. })
  ));
}
