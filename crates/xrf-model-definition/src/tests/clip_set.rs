use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};

use crate::clip_set::{ClipDefinition, ClipLayer, ClipMark, ClipSetDefinition, ClipSetSource};
use crate::model::ModelDefinitions;
use crate::tests::fixtures::{check, create_clip};
use crate::write::definition_text::DefinitionText;

fn write(clips: Vec<ClipDefinition>) -> String {
  let mut text: DefinitionText = DefinitionText::default();

  ClipSetDefinition {
    source: String::from("walk.glb"),
    prefix: String::from("human_"),
    rate: 30.0,
    clips,
  }
  .write("human.walk", &mut text);

  assert_eq!(check(text.clone()), Vec::<String>::new());

  text.into_string()
}

#[test]
fn a_set_says_what_most_clips_do_and_a_clip_only_what_differs() {
  let looped = |name: &str| ClipDefinition {
    is_looped: true,
    ..create_clip(name)
  };
  let text: String = write(vec![
    looped("walk"),
    ClipDefinition {
      speed: 1.2,
      marks: vec![
        ClipMark {
          name: String::from("Left foot"),
          interval: Some([0.0, 0.55]),
        },
        ClipMark {
          name: String::from("Right foot"),
          interval: None,
        },
      ],
      ..looped("limp")
    },
    ClipDefinition {
      blend_in: 0.1,
      ..create_clip("stop")
    },
    ClipDefinition {
      layer: Some(ClipLayer {
        bone: String::from("spine"),
        weight: 0.5,
      }),
      ..looped("hit")
    },
  ]);

  assert_eq!(
    text,
    "[clip_set.human.walk]
source = walk.glb
prefix = human_
rate = 30
loop = true
blend_in = 0.3333
blend_out = 0.3333

[clip_set.human.walk.clips]
limp.speed = 1.2
limp.marks.1 = { name = Left foot, from = 0, to = 0.55 }
limp.marks.2.name = Right foot
stop = { loop = false, blend_in = 0.1 }
hit = { layer_bone = spine, layer_weight = 0.5 }
"
  );
}

#[test]
fn a_mask_is_the_set_s_only_when_no_clip_moves_the_whole_body() {
  let masked = |name: &str| ClipDefinition {
    mask: Some(String::from("legs")),
    ..create_clip(name)
  };
  let layer: ClipDefinition = ClipDefinition {
    layer: Some(ClipLayer {
      bone: String::from("spine"),
      weight: 1.0,
    }),
    ..create_clip("hit")
  };

  let all: String = write(vec![masked("walk"), masked("run"), layer]);

  assert!(all.contains("\nmask = legs\n"), "{all}");
  assert!(!all.contains("walk.mask"), "{all}");

  let some: String = write(vec![masked("walk"), masked("run"), create_clip("fall")]);

  assert!(!some.contains("\nmask"), "{some}");
  assert!(some.contains("walk.mask = legs\nrun.mask = legs\n"), "{some}");
}

/// Reads the one clip set in `text`.
fn read(text: &str) -> ClipSetSource {
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let layer: DefinitionLayer = DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("set.ltx"),
      bytes: text.as_bytes().to_vec(),
    }],
  };
  let definitions: ModelDefinitions = ModelDefinitions::read(&[layer], &mut issues);

  assert!(issues.is_empty(), "{issues:?}");

  definitions.list_clip_sets(&[String::from("human.walk")])[0].clone()
}

#[test]
fn a_game_reads_back_what_a_set_was_written_with() {
  let blended = |name: &str| ClipDefinition {
    blend_in: 0.25,
    blend_out: 0.5,
    ..create_clip(name)
  };
  let clips: Vec<ClipDefinition> = vec![
    ClipDefinition {
      is_looped: true,
      mask: Some(String::from("legs")),
      ..blended("walk")
    },
    ClipDefinition {
      speed: 1.5,
      blend_out: 0.0,
      is_idle: true,
      is_synchronized: true,
      has_root_motion: true,
      marks: vec![
        ClipMark {
          name: String::from("Left"),
          interval: Some([0.25, 0.5]),
        },
        ClipMark {
          name: String::from("Right"),
          interval: None,
        },
      ],
      ..blended("limp")
    },
    ClipDefinition {
      layer: Some(ClipLayer {
        bone: String::from("spine"),
        weight: 0.5,
      }),
      ..blended("hit")
    },
    blended("stand"),
  ];
  let set: ClipSetSource = read(&write(clips.clone()));

  assert_eq!((set.path.as_str(), set.rate), ("walk.glb", 30.0));

  for clip in clips {
    assert_eq!(set.find_clip(&format!("human_{}", clip.name)), Some(clip));
  }
}

#[test]
fn a_clip_keeps_the_case_of_its_name_and_is_found_by_it_in_any() {
  let set: ClipSetSource = read(
    "[clip_set.human.walk]\nsource = walk.glb\nprefix = human_\nblend_in = 0.1\nblend_out = 0.1\nspeed = 2\n\
     clips.limp.speed = 3\n",
  );
  let find = |name: &str| set.find_clip(name).map(|it| (it.name, it.speed));

  assert_eq!(find("human_Limp"), Some((String::from("Limp"), 3.0)));
  assert_eq!(
    find("human_Run"),
    Some((String::from("Run"), 2.0)),
    "one that the set does not name"
  );
  assert_eq!(find("dog_run"), None, "one of another set");
}

#[test]
fn a_mark_with_one_end_alone_goes_to_that_of_the_clip() {
  let set: ClipSetSource = read(
    "[clip_set.human.walk]\nsource = walk.glb\nblend_in = 0.1\nblend_out = 0.1\n\
     clips.limp.marks.1 = { name = start, to = 0.5 }\nclips.limp.marks.2 = { name = end, from = 0.5 }\n",
  );
  let intervals: Vec<Option<[f32; 2]>> = set
    .find_clip("limp")
    .expect("a set without a prefix has every clip")
    .marks
    .into_iter()
    .map(|it| it.interval)
    .collect();

  assert_eq!(intervals, [Some([0.0, 0.5]), Some([0.5, 1.0])]);
}

#[test]
fn a_clip_is_of_the_set_with_the_longest_prefix_of_its_file() {
  let write = |name: &str, file: &str, prefix: &str| {
    format!("[clip_set.{name}]\nsource = {file}\nprefix = {prefix}\nblend_in = 0.1\nblend_out = 0.1\n\n")
  };
  let text: String = [
    write("human.walk", "models\\walk.glb", "human_"),
    write("rifle", "Models/walk.glb", "human_rifle_"),
    write("elsewhere", "models\\run.glb", "human_l"),
  ]
  .concat();
  let set: ClipSetSource = read(&text);

  assert!(set.find_clip("human_rifle_aim").is_none(), "it is of the set rifle");
  assert!(
    set.find_clip("human_limp").is_some(),
    "the longer prefix is of another file"
  );
}

#[test]
fn a_set_of_a_rate_that_no_clip_has_is_reported_and_has_the_default() {
  for rate in ["0", "1e-39", "1001", "NaN"] {
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let layer: DefinitionLayer = DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("set.ltx"),
        bytes: format!("[clip_set.walk]\nsource = walk.glb\nblend_in = 0.1\nblend_out = 0.1\nrate = {rate}\n")
          .into_bytes(),
      }],
    };
    let definitions: ModelDefinitions = ModelDefinitions::read(&[layer], &mut issues);

    assert_eq!(issues.iter().count(), 1, "{rate}: {issues:?}");
    assert_eq!(definitions.list_clip_sets(&[String::from("walk")])[0].rate, 30.0);
  }
}
