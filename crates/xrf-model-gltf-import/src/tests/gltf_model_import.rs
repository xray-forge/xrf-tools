use xrf_error::{XrfError, XrfResult};
use xrf_gltf::json::mesh::Mode;
use xrf_gltf::json::scene::UnitQuaternion;
use xrf_gltf::json::{Index, Node, Skin};
use xrf_gltf::{GltfBuilder, GltfFile, GltfFormat};
use xrf_mesh::Mesh;

use crate::GltfModelImport;
use crate::fixtures::GltfPartFixture;

/// Reads the model whose root node `create` returns.
fn read(create: impl FnOnce(&mut GltfBuilder) -> Index<Node>) -> XrfResult<Vec<Mesh>> {
  let mut builder: GltfBuilder = GltfBuilder::new("test");
  let root: Index<Node> = create(&mut builder);
  let bytes: Vec<u8> = builder.into_content(root, GltfFormat::Binary, "test")?.bytes;

  GltfModelImport::read_meshes(&GltfFile::read(&bytes, |path| {
    Err(XrfError::not_found(path.to_owned()))
  })?)
}

fn read_part(part: GltfPartFixture) -> XrfResult<Vec<Mesh>> {
  read(|builder| part.push_into(builder))
}

fn part_on(node: Node) -> GltfPartFixture {
  GltfPartFixture {
    node,
    ..GltfPartFixture::default()
  }
}

/// Returns the direction that the first triangle faces by the order of its vertices.
fn face(mesh: &Mesh) -> [f32; 3] {
  let [a, b, c]: [[f32; 3]; 3] = std::array::from_fn(|corner| mesh.positions[mesh.indices[corner] as usize]);
  let [u, v]: [[f32; 3]; 2] = [b, c].map(|it| std::array::from_fn(|axis| it[axis] - a[axis]));

  [
    u[1] * v[2] - u[2] * v[1],
    u[2] * v[0] - u[0] * v[2],
    u[0] * v[1] - u[1] * v[0],
  ]
}

#[test]
fn reads_a_part_into_the_space_of_the_game() -> XrfResult {
  assert_eq!(
    read_part(GltfPartFixture {
      material: "wood\\wood_planks\\models.model.001",
      ..GltfPartFixture::default()
    })?,
    [Mesh {
      material: Some("wood\\wood_planks\\models.model".into()),
      positions: vec![[0.0, 0.0, 0.0], [-2.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
      normals: vec![[0.0, 0.0, 1.0]; 3],
      uvs: GltfPartFixture::UVS.to_vec(),
      indices: vec![0, 2, 1],
      ..Mesh::default()
    }]
  );

  Ok(())
}

#[test]
fn places_a_part_as_its_nodes_are() -> XrfResult {
  let meshes: Vec<Mesh> = read(|builder| {
    let half: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let part: Index<Node> = part_on(Node {
      // A quarter turn about Y takes +Z to +X, and the scale is along the part's own axes.
      rotation: Some(UnitQuaternion([0.0, half, 0.0, half])),
      scale: Some([1.0, 3.0, 1.0]),
      ..Node::default()
    })
    .push_into(builder);

    builder.push(Node {
      children: Some(vec![part]),
      translation: Some([10.0, 0.0, 0.0]),
      ..Node::default()
    })
  })?;
  let expect = |found: [f32; 3], wanted: [f32; 3]| {
    assert!(
      found.iter().zip(wanted).all(|(it, other)| (it - other).abs() < 1e-5),
      "{found:?} is not {wanted:?}"
    );
  };

  expect(meshes[0].positions[0], [-10.0, 0.0, 0.0]);
  expect(meshes[0].positions[1], [-10.0, 0.0, -2.0]);
  expect(meshes[0].positions[2], [-10.0, 3.0, 0.0]);
  expect(meshes[0].normals[0], [-1.0, 0.0, 0.0]);

  Ok(())
}

#[test]
fn keeps_the_outside_of_a_part_that_its_node_mirrors() -> XrfResult {
  for scale in [[1.0, 1.0, 1.0], [-1.0, 1.0, 1.0], [-1.0, -1.0, 1.0], [2.0, 0.5, -1.0]] {
    let meshes: Vec<Mesh> = read_part(part_on(Node {
      scale: Some(scale),
      ..Node::default()
    }))?;
    let facing: f32 = face(&meshes[0])
      .iter()
      .zip(meshes[0].normals[0])
      .map(|(it, normal)| it * normal)
      .sum();

    assert!(facing > 0.0, "{scale:?} turns the part inside out");
  }

  Ok(())
}

#[test]
fn draws_parts_in_the_order_of_their_nodes_without_the_hit_shapes() -> XrfResult {
  let meshes: Vec<Mesh> = read(|builder| {
    let children: Vec<Index<Node>> = [("body", "a\\a"), ("hit_box_root", "hit_shape"), ("lid", "b\\b")]
      .map(|(name, material)| {
        GltfPartFixture {
          material,
          ..part_on(Node {
            name: Some(name.into()),
            ..Node::default()
          })
        }
        .push_into(builder)
      })
      .to_vec();

    builder.push(Node {
      children: Some(children),
      ..Node::default()
    })
  })?;

  assert_eq!(
    meshes
      .iter()
      .filter_map(|it| it.material.as_deref())
      .collect::<Vec<&str>>(),
    ["a\\a", "b\\b"]
  );

  Ok(())
}

#[test]
fn refuses_a_part_it_cannot_draw_as_written() {
  let part: fn() -> GltfPartFixture = GltfPartFixture::default;

  for (part, reason) in [
    (
      GltfPartFixture {
        mode: Mode::Lines,
        ..part()
      },
      "part has a part that is no list of triangles",
    ),
    (
      GltfPartFixture { normal: None, ..part() },
      "part has a part without normals",
    ),
    (
      GltfPartFixture {
        normal: Some([f32::NAN, 0.0, 0.0]),
        ..part()
      },
      "part has normals that are no finite numbers",
    ),
    (
      part_on(Node {
        scale: Some([1.0, 0.0, 1.0]),
        ..part().node
      }),
      "part is scaled to nothing",
    ),
    (
      part_on(Node {
        scale: Some([f32::MAX, 1.0, 1.0]),
        ..part().node
      }),
      "part is placed too far away",
    ),
  ] {
    let error: String = read_part(part).expect_err(reason).to_string();

    assert!(error.contains(reason), "{error}");
  }
}

#[test]
fn refuses_a_model_that_bones_move() {
  let error: String = read(|builder| {
    let bone: Index<Node> = builder.push(Node::default());
    let skin: Index<Skin> = builder.push(Skin {
      extensions: None,
      extras: Default::default(),
      inverse_bind_matrices: None,
      joints: vec![bone],
      name: None,
      skeleton: None,
    });

    part_on(Node {
      skin: Some(skin),
      ..GltfPartFixture::default().node
    })
    .push_into(builder)
  })
  .expect_err("a skinned model")
  .to_string();

  assert!(error.contains("part is moved by bones"), "{error}");
}

#[test]
fn refuses_nodes_that_go_round_and_a_scene_that_draws_nothing() {
  let round = read(|builder| {
    builder.push(Node {
      children: Some(vec![Index::new(0)]),
      ..Node::default()
    })
  });
  let empty = read(|builder| builder.push(Node::default()));

  assert!(round.expect_err("a round").to_string().contains("twice"));
  assert!(empty.expect_err("nothing").to_string().contains("nothing to draw"));
}

#[test]
fn refuses_nodes_that_share_a_mesh_past_what_a_model_may_draw() -> XrfResult {
  // Neither node is past it alone, and nothing is read before all are counted.
  let text: &str = r#"{
    "asset": { "version": "2.0" },
    "scenes": [{ "nodes": [0, 1] }],
    "nodes": [{ "mesh": 0 }, { "mesh": 0 }],
    "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
    "accessors": [
      { "bufferView": 0, "componentType": 5126, "count": 5000000, "type": "VEC3", "min": [0, 0, 0], "max": [0, 0, 0] }
    ],
    "bufferViews": [{ "buffer": 0, "byteLength": 60000000 }],
    "buffers": [{ "byteLength": 60000000, "uri": "test.bin" }]
  }"#;
  let file: GltfFile = GltfFile::read(text.as_bytes(), |_| Ok(vec![0; 60_000_000]))?;
  let error: String = GltfModelImport::read_meshes(&file).unwrap_err().to_string();

  assert!(error.contains("draws 10000000 array elements"), "{error}");

  Ok(())
}
