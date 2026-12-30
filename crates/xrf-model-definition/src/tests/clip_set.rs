use crate::clip_set::{ClipDefinition, ClipLayer, ClipMark, ClipSetDefinition};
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
