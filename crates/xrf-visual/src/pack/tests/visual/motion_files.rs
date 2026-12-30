//! Tests of the animation files that visuals share.

use std::path::PathBuf;

use xray_ogf::OgfBoneIkData;
use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_omf::OmfFile;
use xray_skeleton::{SkeletonMotion, SkeletonMotionBank};
use xrf_error::XrfResult;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayAssetType, XrayCachePolicy, XrayCacheStats, XrayLookupScope, XrayMountId, XraySearch, XrayVfs};

use crate::pack::tests::fixtures::{bones, embedded_motions, vector};
use crate::pack::visual::motion::visual_motions::VisualMotions;
use crate::resolve::visual_dependencies::VisualDependencies;
use crate::resolve::visual_motion_dependency::VisualMotionDependency;

fn animation_file(names: &[&str]) -> XrfResult<Vec<u8>> {
  let bank: SkeletonMotionBank = embedded_motions(names);
  let motions: Vec<SkeletonMotion> = bank
    .motions
    .into_iter()
    .map(|mut motion| {
      motion.payload.count = 1;
      // `FL_R_KEY_ABSENT`: one key for all frames.
      motion.payload.keys = [vec![1 << 1], vec![0; 8 + 12]].concat();
      motion
    })
    .collect();
  let mut bytes: Vec<u8> = Vec::new();

  OmfFile {
    bank: SkeletonMotionBank { motions, ..bank },
  }
  .write_to(&mut bytes)?;

  Ok(bytes)
}

fn model() -> VisualMotions {
  let binds: Vec<OgfBoneIkData> = vec![OgfSkeletonFixture::render_bind(
    vector(0.0, 0.0, 0.0),
    vector(0.0, 0.0, 0.0),
  )];

  VisualMotions {
    bones: bones(&[("wpn_body", "")]).bones,
    binds,
    embedded: None,
  }
}

// A level's stalkers all reference the same few files, each many times larger than a model.
#[test]
fn parses_an_animation_file_once_for_every_model_that_references_it() -> XrfResult {
  let root: PathBuf = GeneratedTree::fill(
    "visual_motion_files/shared",
    &[(
      "meshes/actors/stalker_animation.omf",
      animation_file(&["idle", "walk"])?,
    )],
  )?;
  let mut vfs: XrayVfs = XrayVfs::new().with_cache_policy(XrayCachePolicy::none().with(XrayAssetType::Omf));
  let id: XrayMountId = vfs.mount_directory("", root)?;
  let search: XraySearch = XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]));
  let reference: &str = "actors\\stalker_animation";
  let dependencies: VisualDependencies = VisualDependencies {
    textures: Vec::new(),
    motions: vec![VisualMotionDependency {
      reference: String::from(reference),
      resolution: search.resolve(XrayAssetType::Omf, reference)?,
    }],
  };

  model().bake_named(&search, &dependencies, "idle")?;
  model().bake_named(&search, &dependencies, "walk")?;

  assert_eq!(model().list_names(&search, &dependencies), ["idle", "walk"]);
  assert_eq!(
    model().read_skeleton(&search, &dependencies)?.list_motions(),
    ["idle", "walk"]
  );

  let stats: XrayCacheStats = search.get_vfs().get_cache_stats();

  assert_eq!((stats.misses, stats.hits), (1, 3));

  Ok(())
}
