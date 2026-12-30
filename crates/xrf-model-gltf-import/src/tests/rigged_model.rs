use xrf_error::{XrfError, XrfResult};
use xrf_gltf::json::scene::UnitQuaternion;
use xrf_gltf::json::{Index, Node};
use xrf_gltf::{GltfContent, GltfFile, GltfFormat};
use xrf_math::{Cylinder, Obb, Sphere, Vector3d};
use xrf_mesh::{Mesh, MeshSkin};
use xrf_skeleton::{HitShape, Skeleton};

use crate::GltfModelImport;
use crate::fixtures::{GltfPartFixture, GltfRiggedFixture};
use crate::tests::model_file::create_file;

fn name(name: &str) -> Node {
  Node {
    name: Some(name.into()),
    ..Node::default()
  }
}

fn read(model: GltfRiggedFixture) -> XrfResult<(Vec<Mesh>, Skeleton)> {
  let file: GltfFile = create_file(|builder| model.push_into(builder))?;
  let model: GltfModelImport<'_> = GltfModelImport::new(&file)?;

  Ok((model.read_meshes()?, model.read_skeleton()?))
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
    let meshes: Vec<Mesh> = model.read_meshes()?;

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
        shapes: vec![name("hit_box_lid"), name("hit_sphere_lid")],
        ..model()
      },
      "hit_sphere_lid is the second hit shape of its bone",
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
  let error: String = GltfModelImport::new(&file)?.read_meshes().unwrap_err().to_string();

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
  let error: String = GltfModelImport::new(&file)?.read_meshes().unwrap_err().to_string();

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
  let error: String = GltfModelImport::new(&file)?.read_meshes().unwrap_err().to_string();

  assert!(
    error.contains("part is moved by a bone that is not in the scene"),
    "{error}"
  );

  Ok(())
}
