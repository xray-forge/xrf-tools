//! Equipment extraction: section names must stay below the destination, and slots inside the source.

use std::path::{Path, PathBuf};

use xrf_dds::ImageFormat;
use xrf_error::XrfError;
use xrf_image::{Rgba, RgbaImage};
use xrf_ltx::{Ltx, LtxSectionWrite};
use xrf_testing::GeneratedResources;

use crate::equipment::{EquipmentSpriteUnpackOptions, EquipmentSpriteUnpacker};
use crate::report::{SpriteNotice, SpriteNoticeRecorder};

const SENTINEL: &[u8] = b"sentinel";

fn create_root(name: &str) -> PathBuf {
  let root: PathBuf = GeneratedResources::create_dir(&format!("equipment-unpack/{name}")).expect("test root");

  xrf_fs::write(root.join("victim.dds"), SENTINEL).expect("sentinel beside the destination");

  root
}

fn options_for(root: &Path, sections: &[&str]) -> EquipmentSpriteUnpackOptions {
  let mut ltx: Ltx = Ltx::new();

  for (index, section) in sections.iter().enumerate() {
    ltx
      .with_section(*section)
      .set("$inventory_icon", "true")
      .set("inv_grid_x", index)
      .set("inv_grid_y", "0")
      .set("inv_grid_width", "1")
      .set("inv_grid_height", "1");
  }

  EquipmentSpriteUnpackOptions {
    listener: None,
    job: Default::default(),
    ltx,
    source: RgbaImage::from_pixel(50 * sections.len() as u32, 50, Rgba([255, 255, 255, 255])),
    output_path: root.join("out"),
    dds_compression_format: ImageFormat::BC3RgbaUnorm,
    link_policy: Default::default(),
    is_forced: false,
  }
}

fn list_output(root: &Path) -> Vec<PathBuf> {
  xrf_fs::read_dir(root.join("out"))
    .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
    .unwrap_or_default()
}

#[test]
fn replaces_an_existing_icon_only_when_forced() {
  let root: PathBuf = create_root("existing");
  let existing: PathBuf = root.join("out").join("WPN_Old.dds");

  xrf_fs::create_dir_all(root.join("out")).expect("destination");
  xrf_fs::write(&existing, SENTINEL).expect("an earlier icon");

  let mut options: EquipmentSpriteUnpackOptions = options_for(&root, &["wpn_new", "wpn_old"]);
  let error: String = EquipmentSpriteUnpacker::unpack_sprites(options)
    .expect_err("an earlier icon is refused")
    .to_string();

  assert!(error.contains("(WPN_Old.dds)"), "{error}");
  assert_eq!(xrf_fs::read(&existing).expect("the earlier icon"), SENTINEL);
  assert_eq!(list_output(&root).len(), 1);

  options = options_for(&root, &["wpn_new", "wpn_old"]);
  options.is_forced = true;

  assert_eq!(
    EquipmentSpriteUnpacker::unpack_sprites(options).expect("forced, it writes over"),
    2
  );
}

#[test]
fn refuses_a_section_name_that_leaves_the_destination() {
  let absolute: String = GeneratedResources::path("equipment-unpack/absolute/victim")
    .display()
    .to_string();

  for (index, section) in [
    "../victim",
    "..\\victim",
    "nested/../../victim",
    "c:victim",
    absolute.as_str(),
  ]
  .into_iter()
  .enumerate()
  {
    let root: PathBuf = create_root(&format!("escape-{index}"));

    // A valid icon is listed first, so a run that wrote before it checked would leave it behind.
    let result = EquipmentSpriteUnpacker::unpack_sprites(options_for(&root, &["wpn_valid", section]));

    assert!(
      matches!(result, Err(XrfError::Invalid { .. })),
      "section '{section}' must be refused by name"
    );
    assert_eq!(
      xrf_fs::read(root.join("victim.dds")).expect("sentinel"),
      SENTINEL,
      "'{section}' overwrote the sentinel"
    );
    assert!(list_output(&root).is_empty(), "'{section}' left earlier icons behind");
  }
}

#[test]
fn writes_each_icon_under_its_section_name_as_spelled() {
  let root: PathBuf = create_root("valid");

  EquipmentSpriteUnpacker::unpack_sprites(options_for(&root, &["wpn_AK74", "wpn ak74 (old)"])).expect("unpack");

  assert!(root.join("out").join("wpn_AK74.dds").is_file());
  assert!(root.join("out").join("wpn ak74 (old).dds").is_file());
  assert_eq!(xrf_fs::read(root.join("victim.dds")).expect("sentinel"), SENTINEL);
}

#[test]
fn skips_an_icon_whose_pixels_pass_u32() {
  let root: PathBuf = create_root("past-u32");
  let mut options: EquipmentSpriteUnpackOptions = options_for(&root, &["wpn_near", "wpn_far"]);

  // 85,899,346 columns of 50 pixels wrap a `u32` to 4, which would cut the icon from inside the source.
  options.ltx.set_to("wpn_far", "inv_grid_x".into(), "85899346".into());

  let recorder: SpriteNoticeRecorder = SpriteNoticeRecorder::default();

  options.listener = recorder.new_listener();

  let unpacked: u32 = EquipmentSpriteUnpacker::unpack_sprites(options).expect("unpack");

  assert_eq!(unpacked, 1);
  assert_eq!(
    recorder.list_notices(),
    [SpriteNotice::IconOutsideSheet {
      section: String::from("wpn_far")
    }]
  );
  assert!(root.join("out").join("wpn_near.dds").is_file());
  assert!(!root.join("out").join("wpn_far.dds").exists());
}
