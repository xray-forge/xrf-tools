use xrf_visual::VisualBone;

use crate::scene::SceneModel;

fn bone(name: &str, parent_index: Option<u32>) -> VisualBone {
  VisualBone {
    name: String::from(name),
    parent: String::new(),
    parent_index,
    bind_transform: None,
  }
}

#[test]
fn hides_what_hangs_from_a_hidden_bone_whichever_is_listed_first() {
  let bones: Vec<VisualBone> = vec![
    bone("lens", Some(2)),
    bone("root", None),
    bone("scope", Some(1)),
    bone("magazine", Some(1)),
  ];

  assert_eq!(SceneModel::spread_hidden(&bones, |name| name == "scope"), [0, 2]);
  assert!(SceneModel::spread_hidden(&bones, |_| false).is_empty());
}
