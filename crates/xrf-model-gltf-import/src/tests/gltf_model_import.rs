use xrf_error::XrfResult;
use xrf_gltf::json::mesh::{Mode, Primitive, Semantic};
use xrf_gltf::json::scene::UnitQuaternion;
use xrf_gltf::json::validation::Checked;
use xrf_gltf::json::{Accessor, Index, Material, Mesh as GltfMesh, Node};
use xrf_gltf::{GltfBuilder, GltfFile};
use xrf_mesh::Mesh;
use xrf_model_definition::MaterialRemap;

use crate::GltfModelImport;
use crate::fixtures::GltfPartFixture;
use crate::tests::model_file::create_file;

fn read(create: impl FnOnce(&mut GltfBuilder) -> Index<Node>) -> XrfResult<Vec<Mesh>> {
  Ok(
    GltfModelImport::new(&create_file(create)?)?
      .read_parts()?
      .into_iter()
      .map(|it| it.mesh)
      .collect(),
  )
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
fn reads_a_part_of_more_vertices_than_16_bits_count() -> XrfResult {
  const COUNT: usize = 65_538;

  let meshes: Vec<Mesh> = read(|builder| {
    let attributes: Vec<(Checked<Semantic>, Index<Accessor>)> = vec![
      (
        Checked::Valid(Semantic::Positions),
        builder.push_positions(&vec![[1.0; 3]; COUNT]),
      ),
      (
        Checked::Valid(Semantic::Normals),
        builder.push_normals(&vec![[0.0, 0.0, 1.0]; COUNT]),
      ),
      (
        Checked::Valid(Semantic::TexCoords(0)),
        builder.push_texture_coordinates(&vec![[0.0; 2]; COUNT]),
      ),
    ];
    let material: Index<Material> = builder.push(Material {
      name: Some(String::from("wood\\wood_planks\\models.model")),
      ..Material::default()
    });
    let mesh: Index<GltfMesh> = builder.push(GltfMesh {
      extensions: None,
      extras: Default::default(),
      name: None,
      primitives: vec![Primitive {
        attributes: attributes.into_iter().collect(),
        extensions: None,
        extras: Default::default(),
        // Without indices, every three vertices in turn are a triangle.
        indices: None,
        material: Some(material),
        mode: Checked::Valid(Mode::Triangles),
        targets: None,
      }],
      weights: None,
    });

    builder.push(Node {
      mesh: Some(mesh),
      name: Some(String::from("part")),
      ..Node::default()
    })
  })?;

  assert_eq!(meshes[0].positions.len(), COUNT);
  assert_eq!(meshes[0].indices[COUNT - 3..], [65_535, 65_537, 65_536]);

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
      GltfPartFixture {
        indices: [0, 1, 9],
        ..part()
      },
      "part has a part of 3 vertices with a triangle on vertex 9",
    ),
    (
      GltfPartFixture {
        material: "wood\\",
        ..part()
      },
      "part has a part of the material wood\\, which is not named",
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
fn lists_the_fault_of_every_part_of_a_mesh() -> XrfResult {
  let text: &str = r#"{
    "asset": { "version": "2.0" },
    "scenes": [{ "nodes": [0] }],
    "nodes": [{ "name": "car", "mesh": 0 }],
    "meshes": [{ "primitives": [
      { "attributes": { "POSITION": 0 }, "material": 0 },
      { "attributes": { "POSITION": 0 }, "material": 1 }
    ] }],
    "materials": [{ "name": "Metal" }, { "name": "Glass" }],
    "accessors": [
      { "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [0, 0, 0] }
    ],
    "bufferViews": [{ "buffer": 0, "byteLength": 36 }],
    "buffers": [{ "byteLength": 36, "uri": "test.bin" }]
  }"#;
  let file: GltfFile = GltfFile::read(text.as_bytes(), |_| Ok(vec![0; 36]))?;
  let errors: Vec<String> = GltfModelImport::new(&file)?
    .list_errors()
    .iter()
    .map(ToString::to_string)
    .collect();

  assert_eq!(errors.len(), 2, "{errors:?}");
  assert!(errors[0].contains("Metal") && errors[1].contains("Glass"));

  Ok(())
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
  let error: String = GltfModelImport::new(&file).err().expect("too much").to_string();

  assert!(error.contains("has 10000000 array elements"), "{error}");

  Ok(())
}

fn remap(from: &str, to: &str) -> MaterialRemap {
  MaterialRemap {
    from: from.to_owned(),
    to: to.to_owned(),
  }
}

#[test]
fn draws_a_part_with_the_first_material_that_replaces_its_own() -> XrfResult {
  let file: GltfFile = create_file(|builder| {
    GltfPartFixture {
      material: "wood\\planks\\models.model.001",
      ..GltfPartFixture::default()
    }
    .push_into(builder)
  })?;
  let remaps: [MaterialRemap; 3] = [
    remap("wood\\bark\\models.model", "wood\\moss\\models.model"),
    remap("wood\\planks\\models.model", "wood\\snow\\models.model"),
    remap("wood\\planks\\models.model", "wood\\sand\\models.model"),
  ];
  let model: GltfModelImport<'_> = GltfModelImport::new(&file)?.with_material_remaps(&remaps);

  assert_eq!(
    model.read_parts()?[0].mesh.material.as_deref(),
    Some("wood\\snow\\models.model")
  );
  assert_eq!(model.list_unused_remaps().collect::<Vec<_>>(), [&remaps[0]]);

  Ok(())
}

#[test]
fn refuses_a_material_put_in_that_names_no_texture() -> XrfResult {
  let file: GltfFile = create_file(|builder| GltfPartFixture::default().push_into(builder))?;
  let remaps: [MaterialRemap; 1] = [remap("wood\\wood_planks\\models.model", "snow")];
  let error: String = GltfModelImport::new(&file)?
    .with_material_remaps(&remaps)
    .read_parts()
    .unwrap_err()
    .to_string();

  assert!(error.contains("material snow, which is not named"), "{error}");

  Ok(())
}
