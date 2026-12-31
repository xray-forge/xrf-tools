use crate::rig::{JointLimit, RigBone, RigDefinition, RigJoint, RigJointKind, RigMask};
use crate::tests::fixtures::read_tree;
use crate::write::definition_text::DefinitionText;

#[test]
fn writes_bones_and_only_what_their_joints_do() {
  let limit = |minimum: f32, maximum: f32| Some(JointLimit { minimum, maximum });
  let rig: RigDefinition = RigDefinition {
    masks: vec![RigMask {
      name: String::from("legs"),
      bones: vec![String::from("hip"), String::from("knee")],
    }],
    bones: vec![
      RigBone {
        name: String::from("hip"),
        ..RigBone::default()
      },
      RigBone {
        name: String::from("knee"),
        surface: Some(String::from("objects\\dead_body")),
        mass: 7.0,
        center_of_mass: [0.1, 0.0, -0.2],
        ignores_fog: true,
        joint: RigJoint {
          kind: RigJointKind::Ball,
          angular_limits: [limit(-10.0, 45.5), None, limit(0.0, 5.0)],
          friction: 5.0,
          ..RigJoint::default()
        },
        ..RigBone::default()
      },
      RigBone {
        name: String::from("glass"),
        mass: 1.0,
        is_removed_on_break: true,
        joint: RigJoint {
          break_force: Some(100.0),
          break_torque: Some(500.0),
          ..RigJoint::default()
        },
        ..RigBone::default()
      },
    ],
  };
  let mut text: DefinitionText = DefinitionText::default();

  rig.write("human", &mut text);

  assert_eq!(
    text.clone().into_string(),
    r"[rig.human.masks]
legs = [hip, knee]

[rig.human.bones]
hip.mass = 0
knee = { surface = objects\dead_body, mass = 7, center_of_mass = [0.1, 0, -0.2], ignores_fog = true }
knee.joint = { kind = ball, angular_limit_x = [-10, 45.5], angular_limit_z = [0, 5], friction = 5 }
glass = { mass = 1, removed_on_break = true }
glass.joint = { break_force = 100, break_torque = 500 }
"
  );

  let (tree, issues) = read_tree(text.into_string());
  let (_, entry) = tree.list_kind(RigDefinition::KIND).next().expect("the rig is written");

  assert_eq!(issues, Vec::<String>::new());
  assert_eq!(RigDefinition::read(entry), rig);
}

#[test]
fn every_kind_of_joint_is_one_the_schema_knows() {
  let kinds: [RigJointKind; 5] = [
    RigJointKind::Rigid,
    RigJointKind::Ball,
    RigJointKind::Wheel,
    RigJointKind::Slider,
    RigJointKind::Free,
  ];
  let rig: RigDefinition = RigDefinition {
    masks: Vec::new(),
    bones: kinds
      .into_iter()
      .map(|kind| RigBone {
        name: format!("bone_{}", kind.as_word()),
        joint: RigJoint {
          kind,
          linear_limit_z: Some(JointLimit {
            minimum: 0.0,
            maximum: 4.2,
          }),
          ..RigJoint::default()
        },
        ..RigBone::default()
      })
      .collect(),
  };
  let mut text: DefinitionText = DefinitionText::default();

  rig.write("door", &mut text);

  let (tree, issues) = read_tree(text.into_string());
  let (_, entry) = tree.list_kind(RigDefinition::KIND).next().expect("the rig is written");

  assert_eq!(issues, Vec::<String>::new());
  assert_eq!(RigDefinition::read(entry), rig);
}

#[test]
fn what_the_schema_refuses_of_a_bone_is_as_if_it_were_left_out() {
  let (tree, _) = read_tree(String::from(
    "[rig.human.bones]\nknee = { mass = -4, center_of_mass = [1, 2], ignores_rays = perhaps }\n\
     knee.joint = { kind = elbow, angular_limit_x = [10, -10], angular_limit_y = [0, nan], \
     angular_limit_z = [0, 5], friction = inf }\n",
  ));
  let (_, entry) = tree.list_kind(RigDefinition::KIND).next().expect("the rig is written");

  assert_eq!(
    RigDefinition::read(entry).bones,
    [RigBone {
      name: String::from("knee"),
      joint: RigJoint {
        angular_limits: [
          None,
          None,
          Some(JointLimit {
            minimum: 0.0,
            maximum: 5.0,
          }),
        ],
        ..RigJoint::default()
      },
      ..RigBone::default()
    }]
  );
}
