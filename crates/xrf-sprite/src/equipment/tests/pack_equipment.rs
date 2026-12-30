use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use xrf_dds::{DdsFile, DdsMipFilter, DdsMipmaps, ImageFormat};
use xrf_image::{Rgba, RgbaImage};
use xrf_job::{JobHandle, JobOutcome, JobProgress, ProgressSink};
use xrf_ltx::{Ltx, LtxSectionWrite};
use xrf_testing::GeneratedResources;
use xrf_texture::{ImageFileReshape, ImageFileWriter};

use crate::equipment::{EquipmentIconPath, EquipmentSprite, EquipmentSpritePackOptions, EquipmentSpritePacker};
use crate::job_phases::SPRITE_PHASE_PACK_EQUIPMENT;
use crate::report::{SpriteNotice, SpriteNoticeRecorder};

#[derive(Default)]
struct CancelOnFirstIcon {
  job: OnceLock<JobHandle>,
}

impl ProgressSink for CancelOnFirstIcon {
  fn report(&self, progress: &JobProgress) {
    let is_on_an_icon: bool = progress
      .scopes
      .iter()
      .any(|scope| scope.id == SPRITE_PHASE_PACK_EQUIPMENT && scope.completed > 0);

    if is_on_an_icon {
      self.job.get().expect("the sink is given its job").cancel();
    }
  }
}

fn options(name: &str, icons: u32, existing: bool) -> EquipmentSpritePackOptions {
  let root: PathBuf = GeneratedResources::create_dir(&format!("equipment-pack/{name}/{existing}")).unwrap();

  let mut ltx: Ltx = Ltx::new();
  let icon: RgbaImage = RgbaImage::from_pixel(50, 50, Rgba([255, 255, 255, 255]));
  for index in 0..icons {
    ltx
      .with_section(format!("icon_{index}"))
      .set("$inventory_icon", "true")
      .set("inv_grid_x", index)
      .set("inv_grid_y", "0")
      .set("inv_grid_width", "1")
      .set("inv_grid_height", "1");
    icon.save(root.join(format!("icon_{index}.png"))).unwrap();
  }

  let output_path: PathBuf = root.join("atlas.dds");
  if existing {
    let sentinel: RgbaImage = RgbaImage::from_pixel(52, 52, Rgba([255, 255, 255, 255]));
    ImageFileWriter::write_dds(
      &output_path,
      &sentinel,
      ImageFormat::BC3RgbaUnorm,
      ImageFileWriter::UI_MIPMAPS,
    )
    .unwrap();
  }

  EquipmentSpritePackOptions {
    listener: None,
    job: JobHandle::default(),
    ltx,
    source: root,
    output_path,
    gamedata: None,
    dds_compression_format: ImageFormat::BC3RgbaUnorm,
    is_strict: true,
  }
}

fn cancel_on_first_icon(options: &mut EquipmentSpritePackOptions) {
  let sink: Arc<CancelOnFirstIcon> = Arc::new(CancelOnFirstIcon::default());

  options.job = JobHandle::with_interval(Arc::<CancelOnFirstIcon>::clone(&sink), Duration::ZERO);

  assert!(
    sink.job.set(options.job.clone()).is_ok(),
    "the sink is given its job once"
  );
}

fn assert_cancelled_without_publication(
  mut options: EquipmentSpritePackOptions,
  packed: u32,
  skipped: u32,
  is_cancelling: impl Fn(&SpriteNotice) -> bool + Send + Sync + 'static,
) {
  let path: PathBuf = options.output_path.clone();
  let before: Option<Vec<u8>> = path.exists().then(|| xrf_fs::read(&path).unwrap());
  let job: JobHandle = options.job.clone();

  options.listener = Some(Arc::new(move |notice: &SpriteNotice| {
    if is_cancelling(notice) {
      job.cancel();
    }
  }));

  let result = EquipmentSpritePacker::pack_sprites(options).unwrap();

  assert_eq!(result.outcome, JobOutcome::Cancelled);
  assert_eq!(result.packed_count, packed);
  assert_eq!(result.skipped_count, skipped);
  match before {
    Some(bytes) => assert_eq!(xrf_fs::read(path).unwrap(), bytes),
    None => assert!(!path.exists()),
  }
}

#[test]
fn pre_cancelled_pack_preserves_destination() {
  for existing in [false, true] {
    let options = options("pre-cancelled", 1, existing);
    options.job.cancel();
    assert_cancelled_without_publication(options, 0, 0, |_| false);
  }
}

#[test]
fn mid_pack_cancellation_preserves_destination() {
  for existing in [false, true] {
    let mut options = options("mid-pack", 2, existing);
    cancel_on_first_icon(&mut options);
    assert_cancelled_without_publication(options, 1, 0, |_| false);
  }
}

#[test]
fn cancellation_during_final_icon_preserves_destination() {
  for existing in [false, true] {
    let mut options = options("final-icon", 1, existing);
    cancel_on_first_icon(&mut options);
    assert_cancelled_without_publication(options, 1, 0, |_| false);
  }
}

#[test]
fn cancellation_precedes_strict_missing_icon_validation() {
  for existing in [false, true] {
    let options = options("cancelled-missing-icon", 1, existing);
    xrf_fs::remove_file(options.source.join("icon_0.png")).unwrap();
    assert_cancelled_without_publication(options, 0, 1, |notice| {
      matches!(notice, SpriteNotice::IconUnreadable { .. })
    });
  }
}

#[test]
fn cancellation_during_shape_notice_preserves_destination() {
  let options = options("shape-notice", 2, true);
  assert_cancelled_without_publication(options, 2, 0, |notice| {
    matches!(notice, SpriteNotice::SheetReshaped { .. })
  });
}

#[test]
fn notices_a_sheet_written_over_one_of_another_shape() {
  let mut options = options("reshaped", 2, true);
  let path: PathBuf = options.output_path.clone();
  let recorder: SpriteNoticeRecorder = SpriteNoticeRecorder::default();

  options.listener = recorder.new_listener();

  EquipmentSpritePacker::pack_sprites(options).unwrap();

  assert_eq!(
    recorder.list_notices(),
    [SpriteNotice::SheetReshaped {
      path,
      width: 100,
      height: 52,
      mipmap_levels: ImageFileWriter::UI_MIPMAP_LEVELS,
      replaced: ImageFileReshape::Reshaped {
        width: 52,
        height: 52,
        mipmap_levels: ImageFileWriter::UI_MIPMAP_LEVELS,
      },
    }]
  );
}

#[test]
fn completed_pack_publishes_every_icon() {
  for existing in [false, true] {
    let options = options("completed", 2, existing);
    let path: PathBuf = options.output_path.clone();
    let result = EquipmentSpritePacker::pack_sprites(options).unwrap();
    assert_eq!(result.outcome, JobOutcome::Completed);
    assert_eq!(result.packed_count, 2);
    assert_eq!(result.skipped_count, 0);

    let image = DdsFile::read_from_path(&path).unwrap().decode_rgba(0).unwrap();
    assert_eq!(image.dimensions(), (100, 52));
    for (x, y, pixel) in image.enumerate_pixels() {
      // The replaced sheet is white too, 52 pixels a side.
      if y < 50 || (existing && x < 52) {
        assert_eq!(pixel.0, [255, 255, 255, 255]);
      } else {
        assert_eq!(pixel.0[3], 0);
      }
    }
  }
}

/// Adds an item to the config that places itself without marking its icon.
fn place_unmarked(ltx: &mut Ltx, section: &str, x: u32) {
  ltx
    .with_section(section)
    .set("inv_grid_x", x)
    .set("inv_grid_y", "0")
    .set("inv_grid_width", "1")
    .set("inv_grid_height", "1");
}

#[test]
fn draws_over_the_sheet_there_was_and_keeps_the_rest_of_it() {
  let mut options = options("drawn-over", 1, false);
  let path: PathBuf = options.output_path.clone();
  let recorder: SpriteNoticeRecorder = SpriteNoticeRecorder::default();
  let red: Rgba<u8> = Rgba([255, 0, 0, 255]);

  // Larger than the one marked icon needs, so it must not shrink either.
  ImageFileWriter::write_dds(
    &path,
    &RgbaImage::from_pixel(152, 100, red),
    ImageFormat::BC3RgbaUnorm,
    ImageFileWriter::UI_MIPMAPS,
  )
  .unwrap();
  place_unmarked(&mut options.ltx, "unmarked", 2);
  options.listener = recorder.new_listener();

  let result = EquipmentSpritePacker::pack_sprites(options).unwrap();
  let image: RgbaImage = DdsFile::read_from_path(&path).unwrap().decode_rgba(0).unwrap();

  assert!(result.is_update);
  assert_eq!(image.dimensions(), (152, 100));
  assert_eq!(
    image.get_pixel(25, 25).0,
    [255, 255, 255, 255],
    "the marked icon is new"
  );
  assert_eq!(*image.get_pixel(125, 25), red, "the unmarked item keeps its picture");
  assert_eq!(*image.get_pixel(75, 75), red, "so does an area no item has");
  assert_eq!(recorder.list_notices(), []);
}

#[test]
fn notices_the_unmarked_slots_a_new_sheet_leaves_empty() {
  let mut options = options("unmarked-new", 1, false);
  let recorder: SpriteNoticeRecorder = SpriteNoticeRecorder::default();

  // The first shares the marked item's slot, and the last two share theirs.
  place_unmarked(&mut options.ltx, "variant_of_marked", 0);
  place_unmarked(&mut options.ltx, "unmarked", 2);
  place_unmarked(&mut options.ltx, "variant_of_unmarked", 2);
  options.listener = recorder.new_listener();

  let result = EquipmentSpritePacker::pack_sprites(options).unwrap();

  assert!(!result.is_update);
  assert_eq!(result.saved_width, 52, "an empty slot does not widen the sheet");
  assert_eq!(recorder.list_notices(), [SpriteNotice::UnmarkedSlotsEmpty { count: 1 }]);
}

#[test]
fn a_run_that_writes_nothing_says_nothing_of_empty_slots() {
  let mut options = options("unmarked-refused", 2, false);
  let recorder: SpriteNoticeRecorder = SpriteNoticeRecorder::default();

  options.is_strict = true;
  xrf_fs::remove_file(options.source.join("icon_0.png")).unwrap();
  place_unmarked(&mut options.ltx, "unmarked", 4);
  options.listener = recorder.new_listener();

  assert!(EquipmentSpritePacker::pack_sprites(options).is_err());
  assert!(matches!(
    recorder.list_notices().as_slice(),
    [SpriteNotice::IconUnreadable { .. }]
  ));
}

#[test]
fn refuses_to_replace_a_sheet_it_cannot_read() {
  let options = options("unreadable-sheet", 1, false);
  let path: PathBuf = options.output_path.clone();

  xrf_fs::write(&path, b"not a sheet").unwrap();

  assert!(EquipmentSpritePacker::pack_sprites(options).is_err());
  assert_eq!(xrf_fs::read(&path).unwrap(), b"not a sheet");
}

#[test]
fn a_sheet_with_mip_levels_keeps_its_pictures_with_one_level() {
  let options = options("mipped-sheet", 1, false);
  let path: PathBuf = options.output_path.clone();
  let red: Rgba<u8> = Rgba([255, 0, 0, 255]);

  ImageFileWriter::write_dds(
    &path,
    &RgbaImage::from_pixel(128, 64, red),
    ImageFormat::BC3RgbaUnorm,
    DdsMipmaps::Filtered(DdsMipFilter::Box),
  )
  .unwrap();
  EquipmentSpritePacker::pack_sprites(options).unwrap();

  let sheet: DdsFile = DdsFile::read_from_path(&path).unwrap();

  assert_eq!(sheet.metadata().mipmap_levels, 1);
  assert_eq!(*sheet.decode_rgba(0).unwrap().get_pixel(100, 25), red);
}

#[test]
fn unmarked_items_alone_are_no_sheet_to_pack() {
  let mut options = options("unmarked-only", 0, true);
  let path: PathBuf = options.output_path.clone();
  let before: Vec<u8> = xrf_fs::read(&path).unwrap();

  place_unmarked(&mut options.ltx, "unmarked", 0);

  assert!(EquipmentSpritePacker::pack_sprites(options).is_err());
  assert_eq!(xrf_fs::read(&path).unwrap(), before);
}

#[test]
fn notices_two_icons_claiming_one_slot_by_its_cell() {
  let mut options = options("slot-conflict", 3, false);
  let recorder: SpriteNoticeRecorder = SpriteNoticeRecorder::default();

  // The second icon moves onto the third's slot, where only their art differs.
  options.ltx.with_section("icon_1").set("inv_grid_x", "2");
  RgbaImage::from_pixel(50, 50, Rgba([255, 0, 0, 255]))
    .save(options.source.join("icon_2.png"))
    .unwrap();
  options.listener = recorder.new_listener();

  EquipmentSpritePacker::pack_sprites(options).unwrap();

  assert_eq!(
    recorder.list_notices(),
    [SpriteNotice::SlotConflict {
      x: 2,
      y: 0,
      previous: String::from("icon_1"),
      section: String::from("icon_2"),
    }]
  );
}

#[test]
fn resolves_a_custom_icon_path_by_its_marker() {
  let mut options = options("custom-icon", 1, false);
  let configs: PathBuf = PathBuf::from("engine").join("configs");
  let resources: PathBuf = configs.join("..").join("..").join("resources");
  let extension: PathBuf = configs.join("..").join("extensions").join("mod").join("ak.dds");

  options.ltx.directory = Some(configs);

  for (gamedata, custom, expected) in [
    (None, "ui\\ak.dds", resources.join("textures").join("ui").join("ak.dds")),
    (None, "~\\ui\\ak.dds", resources.join("ui").join("ak.dds")),
    (None, "#\\mod\\ak.dds", extension.clone()),
    (
      Some("data"),
      "ui\\ak.dds",
      PathBuf::from("data").join("textures").join("ui").join("ak.dds"),
    ),
    (
      Some("data"),
      "~\\ui\\ak.dds",
      PathBuf::from("data").join("ui").join("ak.dds"),
    ),
    (Some("data"), "#\\mod\\ak.dds", extension),
  ] {
    options.gamedata = gamedata.map(PathBuf::from);
    options.ltx.with_section("icon_0").set("$inventory_icon_path", custom);

    let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_declared_list_from_ltx(&options.ltx);

    assert_eq!(
      EquipmentIconPath::resolve(&options, &sprites[0]).expect("a resolvable path"),
      expected,
      "{custom} with gamedata {gamedata:?}"
    );
  }
}

#[test]
fn refuses_a_custom_icon_path_it_cannot_resolve() {
  // A marker without its separator, or a relative path in a config read from no directory: an error, not a panic.
  for (custom, is_from_directory) in [("~ui\\icon", true), ("#ui\\icon", true), ("ui\\icon", false)] {
    let mut options = options("unresolvable-custom-icon", 1, false);
    options.ltx.with_section("icon_0").set("$inventory_icon_path", custom);
    options.ltx.directory = is_from_directory.then(|| options.source.clone());

    let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_declared_list_from_ltx(&options.ltx);

    assert!(EquipmentIconPath::resolve(&options, &sprites[0]).is_err(), "{custom}");
  }
}

#[test]
fn a_run_without_a_readable_icon_preserves_destination() {
  // With nothing to draw, the sheet would be written blank, strict or not.
  for (existing, is_strict) in [(false, false), (false, true), (true, false), (true, true)] {
    let mut options = options(&format!("missing-icon-{is_strict}"), 1, existing);
    options.is_strict = is_strict;
    xrf_fs::remove_file(options.source.join("icon_0.png")).unwrap();
    let path: PathBuf = options.output_path.clone();
    let before: Option<Vec<u8>> = path.exists().then(|| xrf_fs::read(&path).unwrap());
    let recorder: SpriteNoticeRecorder = SpriteNoticeRecorder::default();

    options.listener = recorder.new_listener();

    assert!(EquipmentSpritePacker::pack_sprites(options).is_err());
    // The refusal names the section; the notice handed out before it says why the icon could not be read.
    assert!(matches!(
      recorder.list_notices().as_slice(),
      [SpriteNotice::IconUnreadable { section, .. }] if section == "icon_0"
    ));
    match before {
      Some(bytes) => assert_eq!(xrf_fs::read(path).unwrap(), bytes),
      None => assert!(!path.exists()),
    }
  }
}
