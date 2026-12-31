use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_8};

use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfFile;
use xrf_gltf::json::Node;
use xrf_gltf::json::animation::{Interpolation, Property};
use xrf_gltf::json::scene::UnitQuaternion;
use xrf_math::{Quaternion, Vector3d};
use xrf_model_definition::{ClipSetSource, ModelDefinitions, RigMask};
use xrf_skeleton::{Clip, ClipMark, ClipSet, ClipTrack};

use crate::fixtures::{GltfClipFixture, GltfRiggedFixture, GltfTrackFixture};
use crate::tests::model_file::create_file;
use crate::{GltfClipImport, GltfModelImport};

/// Quarter turn about Z in glTF's space.
const TURN: [f32; 4] = [0.0, 0.0, FRAC_1_SQRT_2, FRAC_1_SQRT_2];
const REST: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

fn clip(tracks: Vec<GltfTrackFixture>) -> GltfClipFixture {
  GltfClipFixture {
    name: Some("open"),
    tracks,
  }
}

fn read(model: GltfRiggedFixture) -> XrfResult<ClipSet> {
  read_set(model, &ClipSetSource::undescribed("test.glb"), &[])
}

fn read_set(model: GltfRiggedFixture, set: &ClipSetSource, masks: &[RigMask]) -> XrfResult<ClipSet> {
  GltfClipImport::read(create_file(|builder| model.push_into(builder))?, set, masks)
}

/// Returns how the one clip of `model` moves the lid.
fn read_lid(model: GltfRiggedFixture) -> XrfResult<ClipTrack> {
  read(model)?
    .tracks
    .read_tracks(0)?
    .pop()
    .ok_or_else(|| XrfError::not_found("no lid"))
}

fn assert_near(found: &[Vector3d], expected: &[[f32; 3]]) {
  assert_eq!(found.len(), expected.len(), "{found:?}");
  assert!(
    found
      .iter()
      .zip(expected)
      .all(|(found, it)| found.distance(&Vector3d::from(*it)) < 1e-5),
    "{found:?}"
  );
}

#[test]
fn reads_what_a_clip_says_and_plays_it_once_on_the_whole_body() -> XrfResult {
  let set: ClipSet = read(GltfRiggedFixture {
    clips: vec![clip(vec![GltfTrackFixture::default()])],
    ..GltfRiggedFixture::default()
  })?;

  assert_eq!(set.bones, ["body", "lid"]);
  assert!(set.masks.is_empty());
  assert_eq!(
    set.clips,
    [Clip {
      name: String::from("open"),
      frame_rate: 30.0,
      frame_count: 3,
      speed: 1.0,
      blend_in_rate: 4.0,
      blend_out_rate: 4.0,
      is_looped: false,
      mask: None,
      marks: Vec::new(),
    }]
  );

  let tracks: Vec<ClipTrack> = set.tracks.read_tracks(0)?;

  assert_eq!(tracks[0], ClipTrack::default());
  // One key of what the clip leaves as it is at rest.
  assert_eq!(tracks[1].rotations, [Quaternion::IDENTITY]);
  assert_near(
    &tracks[1].translations,
    &[[0.0, 1.0, 0.0], [0.0, 1.5, 0.0], [0.0, 2.0, 0.0]],
  );
  assert!(tracks[1].scales.is_empty());
  assert!(set.tracks.read_tracks(1).is_err());

  Ok(())
}

#[test]
fn samples_each_way_between_keys_at_every_frame() -> XrfResult {
  let sample = |interpolation: Interpolation, times: Vec<f32>, heights: &[f32]| -> XrfResult<Vec<f32>> {
    let track: ClipTrack = read_lid(GltfRiggedFixture {
      clips: vec![clip(vec![GltfTrackFixture {
        interpolation,
        times,
        values: heights.iter().map(|it| [0.0, *it, 0.0, 0.0]).collect(),
        ..GltfTrackFixture::default()
      }])],
      ..GltfRiggedFixture::default()
    })?;

    Ok(track.translations.iter().map(|it| (it.y * 1e4).round() / 1e4).collect())
  };
  let frame: f32 = 1.0 / 30.0;

  assert_eq!(
    sample(Interpolation::Step, vec![0.0, frame * 2.0], &[1.0, 2.0])?,
    [1.0, 1.0, 2.0]
  );
  // The first key holds before it, and the clip ends on the first frame that has all of it.
  assert_eq!(
    sample(Interpolation::Linear, vec![frame, frame * 2.5], &[1.0, 2.5])?,
    [1.0, 1.0, 2.0, 2.5]
  );
  // It leaves the first key upwards at 30 metres a second, which is one a frame.
  assert_eq!(
    sample(
      Interpolation::CubicSpline,
      vec![0.0, frame * 2.0],
      &[9.0, 1.0, 30.0, 0.0, 1.0, 9.0]
    )?,
    [1.0, 1.25, 1.0]
  );
  assert_eq!(
    sample(Interpolation::Linear, vec![0.0, frame * 2.0], &[1.5, 1.5])?,
    [1.5],
    "a held bone has one key"
  );

  Ok(())
}

#[test]
fn turns_the_short_way_in_the_space_of_the_game() -> XrfResult {
  let track: ClipTrack = read_lid(GltfRiggedFixture {
    clips: vec![clip(vec![GltfTrackFixture {
      path: Property::Rotation,
      // The same turn as its opposite, which is the long way from rest.
      values: vec![REST, TURN.map(|it| -it)],
      ..GltfTrackFixture::default()
    }])],
    ..GltfRiggedFixture::default()
  })?;
  let point = |turn: &Quaternion| xrf_math::Affine3d::from_rotation(turn).transform_point(&Vector3d::Y);
  let half: f32 = FRAC_1_SQRT_2;

  // It takes +Y to -X in the file, which is +X in the game.
  assert_near(
    &track.rotations.iter().map(point).collect::<Vec<Vector3d>>(),
    &[[0.0, 1.0, 0.0], [half, half, 0.0], [1.0, 0.0, 0.0]],
  );
  assert_eq!(track.translations, [Vector3d::Y]);

  Ok(())
}

#[test]
fn turns_as_far_by_short_keys_and_along_a_spline() -> XrfResult {
  let turn = |interpolation: Interpolation, times: Vec<f32>, values: Vec<[f32; 4]>| {
    Ok::<Vec<Vector3d>, XrfError>(
      read_lid(GltfRiggedFixture {
        clips: vec![clip(vec![GltfTrackFixture {
          path: Property::Rotation,
          interpolation,
          times,
          values,
          ..GltfTrackFixture::default()
        }])],
        ..GltfRiggedFixture::default()
      })?
      .rotations
      .iter()
      .map(|it| xrf_math::Affine3d::from_rotation(it).transform_point(&Vector3d::Y))
      .collect(),
    )
  };
  let frame: f32 = 1.0 / 30.0;
  let short = |it: [f32; 4]| it.map(|it| it * 0.5);

  // A third of a quarter turn each frame.
  let points: Vec<Vector3d> = turn(
    Interpolation::Linear,
    vec![0.0, frame * 3.0],
    vec![short(REST), short(TURN)],
  )?;

  assert!((points[1].x - 0.5).abs() < 1e-4, "{points:?}");
  assert_near(
    &turn(
      Interpolation::CubicSpline,
      vec![0.0, frame * 2.0],
      vec![[0.0; 4], REST, [0.0; 4], [0.0; 4], TURN, [0.0; 4]],
    )?,
    &[[0.0, 1.0, 0.0], [FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0], [1.0, 0.0, 0.0]],
  );

  Ok(())
}

#[test]
fn leaves_what_has_no_keys_as_the_bone_stands() -> XrfResult {
  // Two negative numbers of a scale turn a bone, and a rotation of nothing does not.
  for (scale, rotation) in [([-2.0, -2.0, 2.0], REST), ([1.0; 3], [0.0; 4])] {
    let model = |paths: &[Property]| GltfRiggedFixture {
      lid: Node {
        name: Some(String::from("lid")),
        rotation: Some(UnitQuaternion(rotation)),
        scale: Some(scale),
        translation: Some([0.0, 1.0, 0.0]),
        ..Node::default()
      },
      clips: vec![clip(
        paths
          .iter()
          .map(|path| {
            let [x, y, z]: [f32; 3] = scale;
            let value: [f32; 4] = match path {
              Property::Rotation => REST,
              Property::Scale => [x, y, z, 0.0],
              _ => [0.0, 1.0, 0.0, 0.0],
            };

            GltfTrackFixture {
              path: *path,
              values: vec![value; 2],
              ..GltfTrackFixture::default()
            }
          })
          .collect(),
      )],
      ..GltfRiggedFixture::default()
    };
    let bind: xrf_math::Affine3d = {
      let file: GltfFile = create_file(|builder| {
        GltfRiggedFixture {
          clips: Vec::new(),
          ..model(&[])
        }
        .push_into(builder)
      })?;

      GltfModelImport::new(&file)?.read_skeleton()?.bones[1].bind
    };

    for paths in [
      &[Property::Translation][..],
      &[Property::Rotation],
      &[Property::Scale],
      &[Property::Rotation, Property::Scale],
    ] {
      let track: ClipTrack = read_lid(model(paths))?;
      let turn: xrf_math::Affine3d = xrf_math::Affine3d::from_rotation(&track.rotations[0]);

      assert_near(
        &[turn.x_axis, turn.y_axis, turn.z_axis],
        &[bind.x_axis.to_array(), bind.y_axis.to_array(), bind.z_axis.to_array()],
      );
      assert_near(&track.translations, &[[0.0, 1.0, 0.0]]);
      assert!(track.scales.is_empty(), "{:?}", track.scales);
    }
  }

  Ok(())
}

#[test]
fn takes_an_armature_into_the_root_and_its_scale_into_the_rest() -> XrfResult {
  let armature: Node = Node {
    rotation: Some(UnitQuaternion(TURN)),
    scale: Some([0.5; 3]),
    translation: Some([3.0, 0.0, 0.0]),
    ..Node::default()
  };
  let track = |node: usize| GltfTrackFixture {
    node,
    ..GltfTrackFixture::default()
  };
  let tracks: Vec<ClipTrack> = read(GltfRiggedFixture {
    armature,
    clips: vec![clip(vec![track(0), track(1)])],
    ..GltfRiggedFixture::default()
  })?
  .tracks
  .read_tracks(0)?;

  // The armature takes the body's +Y to -X, and to half of it, from three metres along X.
  assert_near(
    &tracks[0].translations,
    &[[-2.5, 0.0, 0.0], [-2.25, 0.0, 0.0], [-2.0, 0.0, 0.0]],
  );
  assert_near(
    &tracks[1].translations,
    &[[0.0, 0.5, 0.0], [0.0, 0.75, 0.0], [0.0, 1.0, 0.0]],
  );

  Ok(())
}

#[test]
fn reads_a_scale_against_that_at_rest_and_none_that_stays() -> XrfResult {
  let grow = |to: f32| {
    read_lid(GltfRiggedFixture {
      lid: Node {
        name: Some(String::from("lid")),
        scale: Some([2.0; 3]),
        ..Node::default()
      },
      clips: vec![clip(vec![GltfTrackFixture {
        path: Property::Scale,
        values: vec![[2.0; 4], [2.0, to, 2.0, 0.0]],
        ..GltfTrackFixture::default()
      }])],
      ..GltfRiggedFixture::default()
    })
  };

  assert_near(&grow(4.0)?.scales, &[[1.0; 3], [1.0, 1.5, 1.0], [1.0, 2.0, 1.0]]);
  assert!(grow(2.0)?.scales.is_empty());

  Ok(())
}

#[test]
fn passes_over_what_a_clip_moves_that_is_no_bone() -> XrfResult {
  let set: ClipSet = read(GltfRiggedFixture {
    clips: vec![clip(vec![GltfTrackFixture {
      node: 2,
      ..GltfTrackFixture::default()
    }])],
    ..GltfRiggedFixture::default()
  })?;

  assert_eq!(set.tracks.read_tracks(0)?, [ClipTrack::default(), ClipTrack::default()]);

  Ok(())
}

#[test]
fn samples_each_track_at_its_own_times_beside_those_that_share_theirs() -> XrfResult {
  let tracks: Vec<ClipTrack> = read(GltfRiggedFixture {
    clips: vec![clip(vec![
      GltfTrackFixture {
        node: 0,
        ..GltfTrackFixture::default()
      },
      GltfTrackFixture {
        times: vec![0.0, 1.0 / 30.0],
        values: vec![[0.0, 1.0, 0.0, 0.0], [0.0, 3.0, 0.0, 0.0]],
        ..GltfTrackFixture::default()
      },
      GltfTrackFixture {
        path: Property::Rotation,
        values: vec![REST, TURN],
        ..GltfTrackFixture::default()
      },
    ])],
    ..GltfRiggedFixture::default()
  })?
  .tracks
  .read_tracks(0)?;

  assert_near(
    &tracks[0].translations,
    &[[0.0, 1.0, 0.0], [0.0, 1.5, 0.0], [0.0, 2.0, 0.0]],
  );
  assert_near(
    &tracks[1].translations,
    &[[0.0, 1.0, 0.0], [0.0, 3.0, 0.0], [0.0, 3.0, 0.0]],
  );
  assert_eq!(tracks[1].rotations.len(), 3);
  assert_eq!(tracks[1].rotations[0], Quaternion::IDENTITY);
  assert!((tracks[1].rotations[1].w - FRAC_PI_8.cos()).abs() < 1e-3, "{tracks:?}");

  Ok(())
}

#[test]
fn refuses_clips_that_cannot_be_sampled_as_written() {
  let track = GltfTrackFixture::default;
  let model = |clips: Vec<GltfClipFixture>| GltfRiggedFixture {
    clips,
    ..GltfRiggedFixture::default()
  };

  for (model, reason) in [
    (
      model(vec![GltfClipFixture {
        name: None,
        tracks: vec![track()],
      }]),
      "A clip has no name",
    ),
    (
      model(vec![
        clip(vec![track()]),
        GltfClipFixture {
          name: Some("Open"),
          tracks: vec![track()],
        },
      ]),
      "'Open' has the name of another",
    ),
    (
      model(vec![clip(vec![GltfTrackFixture {
        times: vec![1.0, 0.0],
        ..track()
      }])]),
      "'open' has keys whose times do not go forward",
    ),
    (
      model(vec![clip(vec![GltfTrackFixture {
        times: vec![0.0],
        ..track()
      }])]),
      "moves lid by keys that are not as many as their times",
    ),
    (
      model(vec![clip(vec![GltfTrackFixture {
        times: vec![0.0, 1e9],
        ..track()
      }])]),
      "more than a clip may have",
    ),
    (
      GltfRiggedFixture {
        body: Node {
          name: Some(String::from("body")),
          scale: Some([1.0, 2.0, 1.0]),
          ..Node::default()
        },
        ..model(vec![clip(vec![track()])])
      },
      "moves lid, which is under an uneven or mirroring scale",
    ),
  ] {
    let error: String = read(model).err().expect(reason).to_string();

    assert!(error.contains(reason), "{error}");
  }
}

#[test]
fn refuses_keys_that_are_no_rotation_when_the_clip_plays() -> XrfResult {
  let set: ClipSet = read(GltfRiggedFixture {
    clips: vec![clip(vec![GltfTrackFixture {
      path: Property::Rotation,
      values: vec![REST, [0.0; 4]],
      ..GltfTrackFixture::default()
    }])],
    ..GltfRiggedFixture::default()
  })?;
  let error: String = set.tracks.read_tracks(0).unwrap_err().to_string();

  assert!(error.contains("no rotation"), "{error}");

  Ok(())
}

#[test]
fn lists_the_faults_of_every_clip() -> XrfResult {
  let clip = |name: Option<&'static str>, times: Vec<f32>, values: Vec<[f32; 4]>| GltfClipFixture {
    name,
    tracks: vec![GltfTrackFixture {
      path: Property::Rotation,
      times,
      values,
      ..GltfTrackFixture::default()
    }],
  };
  let list = |clips: Vec<GltfClipFixture>| -> XrfResult<Vec<String>> {
    let model: GltfRiggedFixture = GltfRiggedFixture {
      clips,
      ..GltfRiggedFixture::default()
    };

    Ok(
      GltfClipImport::list_errors(create_file(|builder| model.push_into(builder))?)?
        .iter()
        .map(ToString::to_string)
        .collect(),
    )
  };
  let refused: Vec<String> = list(vec![
    clip(None, vec![0.0], vec![REST]),
    clip(Some("open"), vec![0.0], vec![REST]),
    clip(Some("shut"), vec![1.0, 0.0], vec![REST; 2]),
    clip(Some("lock"), vec![0.0], vec![[0.0; 4]]),
  ])?;

  assert_eq!(refused.len(), 3, "{refused:?}");
  assert!(refused[0].contains("A clip has no name") && refused[1].contains("'shut'"));
  assert!(refused[2].contains("Clip 'lock' does not play"), "{refused:?}");
  assert_eq!(list(vec![clip(Some("open"), vec![0.0], vec![REST])])?, [""; 0]);

  Ok(())
}

/// Reads the clip set in `text`, which is of 15 frames a second and of clips that start with `box_`.
fn create_set(clips: &str) -> ClipSetSource {
  let text: String = format!(
    "[clip_set.box]\nsource = box.glb\nprefix = box_\nrate = 15\nloop = true\nblend_in = 0.5\nblend_out = 0\n{clips}"
  );
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let layer: DefinitionLayer = DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("box.ltx"),
      bytes: text.into_bytes(),
    }],
  };
  let definitions: ModelDefinitions = ModelDefinitions::read(&[layer], &mut issues);

  assert!(issues.is_empty(), "{issues:?}");

  definitions.list_clip_sets(&[String::from("box")])[0].clone()
}

fn create_masks() -> [RigMask; 2] {
  ["body", "lid"].map(|it| RigMask {
    name: format!("{it}_mask"),
    bones: vec![String::from(it)],
  })
}

#[test]
fn plays_the_clips_of_a_set_as_it_says() -> XrfResult {
  // Each lifts the lid to a height of its own.
  let named = |name: &'static str, height: f32| GltfClipFixture {
    name: Some(name),
    tracks: vec![GltfTrackFixture {
      times: vec![0.0, 0.2],
      values: vec![[0.0, 1.0, 0.0, 0.0], [0.0, height, 0.0, 0.0]],
      ..GltfTrackFixture::default()
    }],
  };
  let set: ClipSet = read_set(
    GltfRiggedFixture {
      clips: vec![
        named("barrel_open", 9.0),
        named("box_open", 4.0),
        named("box_hit", 9.0),
        named("box_Shut", 7.0),
      ],
      ..GltfRiggedFixture::default()
    },
    &create_set(
      "clips.shut = { loop = false, speed = 2, mask = lid_mask, blend_out = -0 }\nclips.shut.marks.1 = { name = Click, from = 0.5, to = 1 }\n\
       clips.shut.marks.2.name = Creak\nclips.hit.layer_bone = lid\n",
    ),
    &create_masks(),
  )?;

  assert_eq!(
    set.masks.iter().map(|it| it.name.as_str()).collect::<Vec<&str>>(),
    ["body_mask", "lid_mask"]
  );
  assert_eq!(
    set.clips,
    [
      Clip {
        name: String::from("open"),
        frame_rate: 15.0,
        frame_count: 4,
        speed: 1.0,
        blend_in_rate: 2.0,
        // A blend of no time is over within a frame.
        blend_out_rate: 1000.0,
        is_looped: true,
        mask: None,
        marks: Vec::new(),
      },
      Clip {
        name: String::from("Shut"),
        frame_rate: 15.0,
        frame_count: 4,
        speed: 2.0,
        blend_in_rate: 2.0,
        blend_out_rate: 1000.0,
        is_looped: false,
        mask: Some(1),
        // From the first key to the last, which are three frames apart.
        marks: vec![ClipMark {
          name: String::from("Click"),
          start: 0.1,
          end: 0.2,
        }],
      },
    ]
  );
  // The clips that are left out do not move the keys of the others.
  assert_near(
    &set.tracks.read_tracks(0)?[1].translations,
    &[[0.0, 1.0, 0.0], [0.0, 2.0, 0.0], [0.0, 3.0, 0.0], [0.0, 4.0, 0.0]],
  );
  assert_near(
    &set.tracks.read_tracks(1)?[1].translations,
    &[[0.0, 1.0, 0.0], [0.0, 3.0, 0.0], [0.0, 5.0, 0.0], [0.0, 7.0, 0.0]],
  );

  Ok(())
}

#[test]
fn refuses_a_clip_of_a_mask_that_the_rig_lacks() -> XrfResult {
  let model = GltfRiggedFixture {
    clips: vec![GltfClipFixture {
      name: Some("box_open"),
      tracks: vec![GltfTrackFixture::default()],
    }],
    ..GltfRiggedFixture::default()
  };
  let error: String = read_set(model, &create_set("mask = legs\n"), &create_masks())
    .err()
    .expect("no such mask")
    .to_string();

  assert!(error.contains("'box_open' moves the mask legs"), "{error}");

  Ok(())
}
