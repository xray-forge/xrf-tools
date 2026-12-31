//! Tests of the animation files that visuals share.

use std::path::PathBuf;

use xray_ogf::OgfBoneIkData;
use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_omf::OmfFile;
use xray_skeleton::{SkeletonMotion, SkeletonMotionBank, SkeletonPart};
use xrf_error::XrfResult;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayAssetType, XrayCachePolicy, XrayCacheStats, XrayLookupScope, XrayMountId, XraySearch, XrayVfs};

use crate::animation::animated_skeleton::AnimatedSkeleton;
use crate::animation::animation_clip_info::AnimationClipInfo;
use crate::pack::tests::fixtures::{bones, embedded_motions, vector};
use crate::pack::visual::motion::visual_motion_bake::VisualMotionBake;
use crate::pack::visual::motion::visual_motions::VisualMotions;
use crate::resolve::visual_dependencies::VisualDependencies;
use crate::resolve::visual_motion_dependency::VisualMotionDependency;

/// Creates an animation file whose motions are `names`, played at `speed`, and whose partitions are `parts`, the last
/// of them with the model's bone.
fn animation_file(names: &[&str], speed: f32, parts: &[&str]) -> XrfResult<Vec<u8>> {
  let bank: SkeletonMotionBank = embedded_motions(names);
  let motions: Vec<SkeletonMotion> = bank
    .motions
    .into_iter()
    .map(|mut motion| {
      motion.definition.speed = speed;
      motion.payload.count = 1;
      // `FL_R_KEY_ABSENT`: one key for all frames.
      motion.payload.keys = [vec![1 << 1], vec![0; 8 + 12]].concat();
      motion
    })
    .collect();
  let last: SkeletonPart = bank.parts[0].clone();
  let parts: Vec<SkeletonPart> = parts
    .iter()
    .enumerate()
    .map(|(index, name)| SkeletonPart {
      name: String::from(*name),
      bones: if index + 1 == parts.len() {
        last.bones.clone()
      } else {
        Vec::new()
      },
    })
    .collect();
  let mut bytes: Vec<u8> = Vec::new();

  OmfFile {
    bank: SkeletonMotionBank { motions, parts, ..bank },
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
      animation_file(&["idle", "walk"], 1.0, &["body"])?,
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

#[test]
fn plays_a_motion_from_the_last_animation_file_that_has_it() -> XrfResult {
  let root: PathBuf = GeneratedTree::fill(
    "visual_motion_files/order",
    &[
      (
        "meshes/actors/base.omf",
        animation_file(&["idle", "walk"], 1.0, &["legs", "torso"])?,
      ),
      (
        "meshes/actors/more/first.omf",
        animation_file(&["idle", "run"], 2.0, &["body"])?,
      ),
      (
        "meshes/actors/more/second.omf",
        animation_file(&["idle"], 3.0, &["body"])?,
      ),
    ],
  )?;
  let mut vfs: XrayVfs = XrayVfs::new();
  let id: XrayMountId = vfs.mount_directory("", root)?;
  let search: XraySearch = XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]));
  let dependencies: VisualDependencies = VisualDependencies {
    textures: Vec::new(),
    motions: ["actors\\base", "actors\\more\\*.omf"]
      .into_iter()
      .map(|reference| {
        Ok(VisualMotionDependency {
          reference: String::from(reference),
          resolution: search.resolve(XrayAssetType::Omf, reference)?,
        })
      })
      .collect::<XrfResult<_>>()?,
  };
  let skeleton: AnimatedSkeleton = model().read_skeleton(&search, &dependencies)?;

  for (name, speed) in [("idle", 3.0), ("run", 2.0), ("walk", 1.0)] {
    let info: AnimationClipInfo = skeleton.find_clip_info(name).expect("expect the motion found");

    let described: VisualMotionBake = model().describe_named(&search, &dependencies, name)?;

    assert_eq!(info.speed.round(), speed, "{name}");
    assert_eq!(described.speed.round(), speed, "{name} described");
  }

  assert_eq!(skeleton.get_partition(0), Some(1), "the partitions of the first file");

  Ok(())
}
