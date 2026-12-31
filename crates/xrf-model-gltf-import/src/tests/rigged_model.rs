use xrf_error::{XrfError, XrfResult};
use xrf_gltf::json::scene::UnitQuaternion;
use xrf_gltf::json::{Index, Node};
use xrf_gltf::{GltfContent, GltfFile, GltfFormat};
use xrf_math::{Cylinder, Obb, Sphere, Vector3d};
use xrf_mesh::{Mesh, MeshSkin};
use xrf_model_definition::{JointLimit as RigLimit, RigBone, RigDefinition, RigJoint, RigJointKind};
use xrf_skeleton::{Bone, BoneJoint, HitShape, JointLimit, Skeleton};

use crate::GltfModelImport;
use crate::fixtures::{GltfPartFixture, GltfRiggedFixture};
use crate::tests::model_file::create_file;

fn read_meshes(model: &GltfModelImport<'_>) -> XrfResult<Vec<Mesh>> {
  Ok(model.read_parts()?.into_iter().map(|it| it.mesh).collect())
}

fn name(name: &str) -> Node {
  Node {
    name: Some(name.into()),
    ..Node::default()
  }
}

fn read(model: GltfRiggedFixture) -> XrfResult<(Vec<Mesh>, Skeleton)> {
  let file: GltfFile = create_file(|builder| model.push_into(builder))?;
  let model: GltfModelImport<'_> = GltfModelImport::new(&file)?;

  Ok((read_meshes(&model)?, model.read_skeleton()?))
}

fn read_shape(shape: Node) -> XrfResult<Option<HitShape>> {
  let (_, mut skeleton) = read(GltfRiggedFixture {
    shapes: vec![shape],
    ..GltfRiggedFixture::default()
  })?;

  Ok(skeleton.bones[1].shape.take())
}

#[test]
fn reads_the_bones_of_a_model_and_what_they_move() -> XrfResult {
  let (meshes, skeleton) = read(GltfRiggedFixture::default())?;
  let [body, lid] = &skeleton.bones[..] else {
    panic!("{skeleton:?}");
  };

  assert_eq!((body.name.as_str(), body.parent), ("body", None));
  assert_eq!((lid.name.as_str(), lid.parent), ("lid", Some(0)));
  assert_eq!(lid.bind.translation, Vector3d::new(0.0, 1.0, 0.0));
  // The skin lists the bones the other way round.
  assert_eq!(
    meshes[0].skin,
    Some(MeshSkin {
      bones: vec![[0, 0, 0, 0], [1, 0, 0, 0], [1, 0, 0, 0]],
      weights: vec![[1.0, 0.0, 0.0, 0.0], [0.25, 0.75, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]],
    })
  );
  assert_eq!(meshes[0].positions[1], [-2.0, 0.0, 0.0]);

  Ok(())
}

#[test]
fn takes_what_the_file_does_not_tell_of_a_bone_from_its_rig() -> XrfResult {
  let file: GltfFile = create_file(|builder| GltfRiggedFixture::default().push_into(builder))?;
  let rig: RigDefinition = RigDefinition {
    bones: vec![
      RigBone {
        name: String::from("tail"),
        mass: 1.0,
        ..RigBone::default()
      },
      RigBone {
        name: String::from("Lid"),
        surface: Some(String::from("objects\\metal")),
        mass: 7.0,
        ignores_rays: true,
        ignores_physics: true,
        joint: RigJoint {
          kind: RigJointKind::Ball,
          angular_limits: [Some((-10.0, 90.0)), Some((-10.0, 90.0)), None]
            .map(|it| it.map(|(minimum, maximum)| RigLimit { minimum, maximum })),
          ..RigJoint::default()
        },
        ..RigBone::default()
      },
    ],
    masks: Vec::new(),
  };
  let bare: Skeleton = GltfModelImport::new(&file)?.read_skeleton()?;
  let skeleton: Skeleton = GltfModelImport::new(&file)?.with_rig(Some(&rig)).read_skeleton()?;
  let [least, most] = [10.0_f32, 90.0].map(f32::to_radians);

  assert_eq!(skeleton.bones[0], bare.bones[0]);
  assert_eq!(
    skeleton.bones[1],
    Bone {
      surface: String::from("objects\\metal"),
      mass: 7.0,
      ignores_rays: true,
      ignores_physics: true,
      joint: Some(BoneJoint {
        limits: [
          JointLimit {
            minimum: -least,
            maximum: most,
          },
          // The mirror turns it the other way round.
          JointLimit {
            minimum: -most,
            maximum: least,
          },
          JointLimit::default(),
        ],
      }),
      ..bare.bones[1].clone()
    }
  );

  Ok(())
}

#[test]
fn a_joint_of_each_kind_turns_about_the_axes_that_it_leaves_free() -> XrfResult {
  let file: GltfFile = create_file(|builder| GltfRiggedFixture::default().push_into(builder))?;
  let list_turns = |kind: RigJointKind| -> XrfResult<Option<[f32; 3]>> {
    let rig: RigDefinition = RigDefinition {
      bones: vec![RigBone {
        name: String::from("lid"),
        joint: RigJoint {
          kind,
          angular_limits: [Some(RigLimit {
            minimum: 0.0,
            maximum: 90.0,
          }); 3],
          ..RigJoint::default()
        },
        ..RigBone::default()
      }],
      masks: Vec::new(),
    };
    let skeleton: Skeleton = GltfModelImport::new(&file)?.with_rig(Some(&rig)).read_skeleton()?;

    Ok(skeleton.bones[1].joint.as_ref().map(|it| {
      it.limits
        .each_ref()
        .map(|it| (it.maximum - it.minimum).to_degrees().round())
    }))
  };

  assert_eq!(list_turns(RigJointKind::Rigid)?, None);
  assert_eq!(list_turns(RigJointKind::Ball)?, Some([90.0; 3]));
  assert_eq!(list_turns(RigJointKind::Wheel)?, Some([90.0, 0.0, 360.0]));
  assert_eq!(list_turns(RigJointKind::Slider)?, Some([0.0, 0.0, 90.0]));
  assert_eq!(list_turns(RigJointKind::Free)?, Some([360.0; 3]));

  Ok(())
}

#[test]
fn turns_a_bone_into_the_space_of_the_game() -> XrfResult {
  let half: f32 = std::f32::consts::FRAC_1_SQRT_2;
  let (_, skeleton) = read(GltfRiggedFixture {
    lid: Node {
      // A quarter turn about Y takes +X to -Z, which the game's space has as -X to -Z.
      rotation: Some(UnitQuaternion([0.0, half, 0.0, half])),
      translation: Some([3.0, 1.0, 0.0]),
      ..name("lid")
    },
    inverse_binds: [
      [
        0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, -1.0, -3.0, 1.0,
      ],
      GltfRiggedFixture::invert_bind(1.0, 0.0),
    ],
    ..GltfRiggedFixture::default()
  })?;
  let turned: Vector3d = skeleton.bones[1].bind.transform_point(&Vector3d::new(-1.0, 0.0, 0.0));

  assert!(turned.distance(&Vector3d::new(-3.0, 1.0, -1.0)) < 1e-6, "{turned:?}");

  Ok(())
}

#[test]
fn takes_the_scale_of_an_armature_off_its_bones() -> XrfResult {
  let (meshes, skeleton) = read(GltfRiggedFixture {
    armature: Node {
      scale: Some([0.5; 3]),
      ..Node::default()
    },
    inverse_binds: [
      GltfRiggedFixture::invert_bind(0.5, 0.5),
      GltfRiggedFixture::invert_bind(0.5, 0.0),
    ],
    ..GltfRiggedFixture::default()
  })?;

  assert_eq!(skeleton.bones[1].bind.x_axis, Vector3d::X);
  assert_eq!(skeleton.bones[1].bind.translation, Vector3d::new(0.0, 0.5, 0.0));
  assert_eq!(meshes[0].positions[1], [-2.0, 0.0, 0.0]);

  Ok(())
}

#[test]
fn binds_a_part_without_a_skin_to_the_bone_it_is_on() -> XrfResult {
  // The bones are in the scene with the part that they move, or without it, when nothing drawn uses the skin.
  for is_rigid in [false, true] {
    let file: GltfFile = create_file(|builder| {
      let part: Index<Node> = GltfPartFixture::default().push_into(builder);
      let armature: Index<Node> = GltfRiggedFixture {
        body: Node {
          mesh: builder.get_document().nodes[part.value()].mesh,
          ..name("body")
        },
        ..GltfRiggedFixture::default()
      }
      .push_into(builder);

      match &builder.get_document().nodes[armature.value()].children {
        Some(children) if is_rigid => children[1],
        _ => armature,
      }
    })?;
    let model: GltfModelImport<'_> = GltfModelImport::new(&file)?;
    let meshes: Vec<Mesh> = read_meshes(&model)?;

    assert_eq!(meshes.len(), if is_rigid { 1 } else { 2 });
    assert_eq!(model.read_skeleton()?.bones.len(), 2);
    assert_eq!(
      meshes.last().and_then(|it| it.skin.clone()),
      Some(MeshSkin {
        bones: vec![[0; 4]; 3],
        weights: vec![[1.0, 0.0, 0.0, 0.0]; 3],
      })
    );
  }

  Ok(())
}

#[test]
fn reads_hit_shapes_of_the_size_that_their_nodes_give() -> XrfResult {
  let center: Vector3d = Vector3d::new(-3.0, 0.0, 0.0);
  let place = |name: &str, scale: [f32; 3]| Node {
    name: Some(name.into()),
    translation: Some([3.0, 0.0, 0.0]),
    scale: Some(scale),
    ..Node::default()
  };

  assert_eq!(
    read_shape(place("hit_box_lid", [2.0, 1.0, 1.0]))?,
    Some(HitShape::Box(Obb {
      rotation: [Vector3d::X, Vector3d::Y, Vector3d::Z],
      center,
      half_extents: Vector3d::new(2.0, 2.0, 3.0),
    }))
  );
  assert_eq!(
    read_shape(place("hit_sphere_lid", [6.0, 3.0, 2.0]))?,
    Some(HitShape::Sphere(Sphere { center, radius: 6.0 }))
  );
  assert_eq!(
    read_shape(place("hit_cylinder_lid", [3.0, 1.0, 1.0]))?,
    Some(HitShape::Cylinder(Cylinder {
      center,
      direction: Vector3d::Y,
      height: 4.0,
      radius: 3.0,
    }))
  );

  Ok(())
}

#[test]
fn reads_a_turned_hit_shape_under_a_scaled_armature() -> XrfResult {
  let half: f32 = std::f32::consts::FRAC_1_SQRT_2;
  let (_, skeleton) = read(GltfRiggedFixture {
    armature: Node {
      scale: Some([0.5; 3]),
      ..Node::default()
    },
    inverse_binds: [
      GltfRiggedFixture::invert_bind(0.5, 0.5),
      GltfRiggedFixture::invert_bind(0.5, 0.0),
    ],
    shapes: vec![Node {
      // A quarter turn about Z takes +Y to -X, which is +X in the game's space.
      rotation: Some(UnitQuaternion([0.0, 0.0, half, half])),
      translation: Some([3.0, 0.0, 1.0]),
      scale: Some([3.0, 1.0, 1.0]),
      ..name("hit_cylinder_lid")
    }],
    ..GltfRiggedFixture::default()
  })?;
  let Some(HitShape::Cylinder(shape)) = &skeleton.bones[1].shape else {
    panic!("{skeleton:?}");
  };

  assert!(
    shape.center.distance(&Vector3d::new(-1.5, 0.0, 0.5)) < 1e-6,
    "{shape:?}"
  );
  assert!(shape.direction.distance(&Vector3d::X) < 1e-6, "{shape:?}");
  assert!((shape.height - 2.0).abs() < 1e-6, "{shape:?}");
  assert!((shape.radius - 1.5).abs() < 1e-6, "{shape:?}");

  Ok(())
}

#[test]
fn refuses_bones_that_cannot_move_the_model_as_written() {
  let model: fn() -> GltfRiggedFixture = GltfRiggedFixture::default;
  let part = |joints: [u16; 4], weights: [f32; 4]| GltfRiggedFixture {
    part: GltfPartFixture {
      joints: Some([joints; 3]),
      weights: [weights; 3],
      ..GltfPartFixture::default()
    },
    ..model()
  };

  for (model, reason) in [
    (
      GltfRiggedFixture {
        lid: Node {
          translation: Some([0.0, 2.0, 0.0]),
          ..name("lid")
        },
        ..model()
      },
      "part was bound to its bones in another pose",
    ),
    (
      GltfRiggedFixture {
        lid: name("Body"),
        ..model()
      },
      "Body is the name of two bones",
    ),
    (
      GltfRiggedFixture {
        lid: Node::default(),
        ..model()
      },
      "A bone has no name",
    ),
    (
      GltfRiggedFixture {
        lid: Node {
          scale: Some([-1.0, 1.0, 1.0]),
          ..name("lid")
        },
        ..model()
      },
      "lid is a sheared or mirrored bone",
    ),
    (part([7, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]), "moved by bone 7 of 2"),
    (part([0; 4], [0.0; 4]), "a vertex that no bone moves"),
    (
      GltfRiggedFixture {
        part: GltfPartFixture::default(),
        ..model()
      },
      "part has a part without bones",
    ),
    (
      GltfRiggedFixture {
        shapes: vec![name("hit_box_lid"), name("hit_box_lid.001")],
        ..model()
      },
      "hit_box_lid.001 is the second hit shape of its bone",
    ),
    (
      GltfRiggedFixture {
        shapes: vec![name("hit_ball_lid")],
        ..model()
      },
      "hit_ball_lid is no known hit shape",
    ),
  ] {
    let error: String = read(model).expect_err(reason).to_string();

    assert!(error.contains(reason), "{error}");
  }
}

#[test]
fn lists_every_fault_of_a_model_at_once() -> XrfResult {
  let file: GltfFile = create_file(|builder| {
    let shapes: Vec<Node> = vec![
      // An edit of each: scaled unevenly, and copied with a name of its own.
      name("hit_sphere_lid"),
      Node {
        scale: Some([3.0, 1.0, 2.0]),
        ..name("hit_cylinder_lid")
      },
      name("hit_ball"),
      name("hit_box_lid"),
      name("hit_box_lid.001"),
    ];
    let model = GltfRiggedFixture {
      shapes,
      part: GltfPartFixture {
        material: "Material.001",
        ..GltfRiggedFixture::default().part
      },
      ..GltfRiggedFixture::default()
    }
    .push_into(builder);
    // Neither is on a bone, and the second is a shape whose mesh is gone.
    let renamed = GltfPartFixture {
      node: name("Sphere"),
      material: "hit_shape",
      ..GltfPartFixture::default()
    }
    .push_into(builder);
    let empty = builder.push(name("hit_box_tail"));

    builder.push(Node {
      children: Some(vec![model, renamed, empty]),
      ..Node::default()
    })
  })?;
  let errors: Vec<String> = GltfModelImport::new(&file)?
    .list_errors()
    .iter()
    .map(ToString::to_string)
    .collect();
  let expected: [&str; 7] = [
    "part has a part of the material Material, which is not named <texture>\\<shader>",
    "hit_sphere_lid is no sphere any more",
    "hit_cylinder_lid is no cylinder along its own Y any more",
    "hit_ball is no known hit shape",
    "hit_box_lid.001 is the second hit shape of its bone",
    "Sphere has the material of a hit shape, and its name does not start with hit_",
    "hit_box_tail is under no bone",
  ];

  assert_eq!(errors.len(), expected.len(), "{errors:?}");

  for (error, expected) in errors.iter().zip(expected) {
    assert!(error.contains(expected), "{error}");
  }

  Ok(())
}

#[test]
fn refuses_a_hit_shape_that_is_sheared_or_out_of_reach() {
  let sheared: Node = Node {
    matrix: Some([
      1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]),
    ..name("hit_box_lid")
  };
  let large: Node = Node {
    scale: Some([f32::MAX, 1.0, 1.0]),
    ..name("hit_box_lid")
  };

  for (shape, reason) in [(sheared, "is sheared"), (large, "is too large")] {
    let error: String = read_shape(shape).expect_err(reason).to_string();

    assert!(error.contains(reason), "{error}");
  }
}

#[test]
fn refuses_a_second_skeleton() -> XrfResult {
  let file: GltfFile = create_file(|builder| {
    let models: Vec<Index<Node>> = ["rig", "other"]
      .map(|rig| {
        GltfRiggedFixture {
          armature: name(rig),
          ..GltfRiggedFixture::default()
        }
        .push_into(builder)
      })
      .to_vec();

    // The scene has both at its top only when it has no other node there.
    builder.push(Node {
      children: Some(models),
      ..name("scene")
    })
  })?;

  // Under one node they are one skeleton, whose bones then share names.
  let error: String = GltfModelImport::new(&file).err().expect("two of a name").to_string();

  assert!(error.contains("body is the name of two bones"), "{error}");

  let text: &str = r#"{
    "asset": { "version": "2.0" },
    "scenes": [{ "nodes": [0, 1] }],
    "nodes": [{ "name": "rig", "children": [2] }, { "name": "other", "children": [3] }, { "name": "a" }, { "name": "b" }],
    "skins": [{ "joints": [2] }, { "joints": [3] }, { "joints": [2] }]
  }"#;
  let file: GltfFile = GltfFile::read(text.as_bytes(), |path| Err(XrfError::not_found(path.to_owned())))?;
  let error: String = GltfModelImport::new(&file).err().expect("two skeletons").to_string();

  assert!(error.contains("has 2 skeletons: rig, other"), "{error}");

  // One that has the bones of both makes them one, wherever it stands.
  let joined: String = text.replace(r#"{ "joints": [2] }]"#, r#"{ "joints": [2, 3] }]"#);
  let file: GltfFile = GltfFile::read(joined.as_bytes(), |path| Err(XrfError::not_found(path.to_owned())))?;

  assert_eq!(GltfModelImport::new(&file)?.read_skeleton()?.bones.len(), 2);

  Ok(())
}

#[test]
fn refuses_a_part_and_a_hit_shape_that_are_on_no_bone() -> XrfResult {
  let file: GltfFile = create_file(|builder| {
    let loose = GltfPartFixture {
      node: name("loose"),
      ..GltfPartFixture::default()
    }
    .push_into(builder);
    let model = GltfRiggedFixture::default().push_into(builder);

    builder.push(Node {
      children: Some(vec![model, loose]),
      ..Node::default()
    })
  })?;
  let error: String = GltfModelImport::new(&file)?.read_parts().unwrap_err().to_string();

  assert!(error.contains("loose is on no bone"), "{error}");

  let file: GltfFile = create_file(|builder| {
    GltfPartFixture {
      node: name("hit_box_crate"),
      ..GltfPartFixture::default()
    }
    .push_into(builder)
  })?;
  let error: String = GltfModelImport::new(&file)?.read_skeleton().unwrap_err().to_string();

  assert!(error.contains("hit_box_crate is under no bone"), "{error}");

  Ok(())
}

#[test]
fn refuses_a_fifth_bone_of_a_vertex_and_a_bone_outside_the_scene() -> XrfResult {
  let GltfContent { bytes, buffer } = GltfRiggedFixture::default().write(GltfFormat::Text, "test")?;
  let text: String = String::from_utf8(bytes).map_err(|error| XrfError::invalid(error.to_string()))?;
  let arrays: Vec<u8> = buffer.expect("a file of arrays").bytes;
  let file: GltfFile = GltfFile::read(
    text.replace("\"WEIGHTS_0\"", "\"JOINTS_1\":0,\"WEIGHTS_0\"").as_bytes(),
    |_| Ok(arrays.clone()),
  )?;
  let error: String = GltfModelImport::new(&file)?.read_parts().unwrap_err().to_string();

  assert!(
    error.contains("part has vertices that more than 4 bones move"),
    "{error}"
  );

  let file: GltfFile = create_file(|builder| {
    let armature: Index<Node> = GltfRiggedFixture::default().push_into(builder);

    // The part alone, whose skin still names the bones.
    builder.get_document().nodes[armature.value()]
      .children
      .as_ref()
      .expect("a part and a bone")[0]
  })?;
  let error: String = GltfModelImport::new(&file)?.read_parts().unwrap_err().to_string();

  assert!(
    error.contains("part is moved by a bone that is not in the scene"),
    "{error}"
  );

  Ok(())
}
