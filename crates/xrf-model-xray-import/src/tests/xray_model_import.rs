use std::path::PathBuf;

use serde_json::{Value, json};
use xray_ogf::{OgfFile, OgfVertexLink};
use xrf_error::XrfResult;
use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Quat, Vec3};
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XraySearch, XraySearchPlan};
use xrf_visual::{VisualBone, VisualPacker, VisualTransform};

use crate::fixtures::PartFixture;
use crate::{ImportedModel, XrayModelImport};

/// Imports `meshes\weapons\gun.ogf` made of `parts`, in a tree that holds the texture `wpn\gun`.
fn import(tree: &str, parts: &[PartFixture]) -> XrfResult<ImportedModel> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("model-import/{tree}"))?;

  xrf_fs::create_dir_all(root.join("textures/wpn"))?;
  xrf_fs::write(root.join("textures/wpn/gun.dds"), b"dds")?;

  let search: XraySearch = XraySearchPlan::new()
    .with_root_mode("tree", &root, XrayMountMode::Directory)?
    .open()?;

  XrayModelImport::new(&search).import(
    PartFixture::render_model(parts)?,
    &XrayLogicalPath::new("meshes\\weapons\\gun.ogf")?,
  )
}

/// Splits a `.glb` into its document and its buffer.
fn read(model: &ImportedModel) -> (Value, &[u8]) {
  let length: usize = u32::from_le_bytes(model.bytes[12..16].try_into().expect("a length")) as usize;

  (
    serde_json::from_slice(&model.bytes[20..20 + length]).expect("expect a document"),
    &model.bytes[28 + length..],
  )
}

/// Returns the floats of an accessor.
fn read_floats(document: &Value, buffer: &[u8], accessor: &Value) -> Vec<f32> {
  let view: &Value = &document["bufferViews"][index(&document["accessors"][index(accessor)]["bufferView"])];
  let start: usize = index(&view["byteOffset"]);

  buffer[start..start + index(&view["byteLength"])]
    .as_chunks::<4>()
    .0
    .iter()
    .map(|it| f32::from_le_bytes(*it))
    .collect()
}

fn index(value: &Value) -> usize {
  value.as_u64().expect("expect an index") as usize
}

fn floats<const N: usize>(value: &Value) -> [f32; N] {
  serde_json::from_value::<Vec<f32>>(value.clone())
    .expect("expect numbers")
    .try_into()
    .expect("expect their count")
}

fn links(shares: &[(u16, f32)]) -> Vec<OgfVertexLink> {
  shares
    .iter()
    .map(|(bone, weight)| OgfVertexLink {
      bone: *bone,
      weight: *weight,
    })
    .collect()
}

fn get_error(result: XrfResult<ImportedModel>) -> String {
  result.expect_err("expect the model to be refused").to_string()
}

#[test]
fn mirrors_x_turns_triangles_over_and_makes_normals_unit() -> XrfResult {
  let model: ImportedModel = import("space", &[PartFixture::new("wpn\\gun", "models\\model")])?;
  let (document, buffer) = read(&model);
  let part: &Value = &document["meshes"][0]["primitives"][0];
  let indices: usize = index(&document["accessors"][index(&part["indices"])]["bufferView"]);
  let start: usize = index(&document["bufferViews"][indices]["byteOffset"]);

  assert_eq!(
    read_floats(&document, buffer, &part["attributes"]["POSITION"]),
    [0.0, 0.0, 1.0, 0.0, 1.0, 1.0, -1.0, 0.0, 1.0]
  );
  assert_eq!(
    read_floats(&document, buffer, &part["attributes"]["NORMAL"])[..3],
    [0.0, 0.0, 1.0]
  );
  assert_eq!(buffer[start..start + 12], [0, 0, 1, 0, 2, 0, 0, 0, 1, 0, 2, 0]);
  assert_eq!((model.vertices, model.triangles), (3, 2));

  Ok(())
}

#[test]
fn places_bones_in_the_space_of_the_mesh_so_that_each_undoes_its_inverse_bind() -> XrfResult {
  let parts: [PartFixture; 1] = [PartFixture::new("wpn\\gun", "models\\model")];
  let model: ImportedModel = import("skeleton", &parts)?;
  let (document, buffer) = read(&model);
  let nodes: &Value = &document["nodes"];
  let skin: &Value = &document["skins"][0];
  let inverses: Vec<f32> = read_floats(&document, buffer, &skin["inverseBindMatrices"]);
  let drawn: Vec<VisualBone> = VisualPacker::pack(&OgfFile::read_from_bytes(PartFixture::render_model(&parts)?)?)
    .description
    .bones;
  let place = |node: usize| {
    Mat4::from_rotation_translation(
      Quat::from_array(floats(&nodes[node]["rotation"])),
      Vec3::from_array(floats(&nodes[node]["translation"])),
    )
  };

  // The hit shape of the third bone is the first node.
  assert_eq!(skin["joints"], json!([1, 2, 3]));
  assert_eq!(nodes[1]["children"], json!([2, 3]));
  assert_eq!(nodes[3]["children"], json!([0]));
  assert_eq!(nodes[0]["name"], format!("hit_sphere_{}", drawn[2].name));
  assert_eq!(model.shapes, 1);
  assert_eq!(model.skipped_shapes, [drawn[1].name.as_str()]);
  assert_eq!(
    nodes[index(&document["scenes"][0]["nodes"][0])]["children"],
    json!([1, 4])
  );

  for (joint, inverse) in inverses.as_chunks::<16>().0.iter().enumerate() {
    let written: Mat4 = if joint == 0 {
      place(1)
    } else {
      place(1) * place(joint + 1)
    };
    let bind: Mat4 = Mat4::from_cols_array(&drawn[joint].bind_transform.as_ref().expect("a bind pose").to_matrix());
    // The renderer negates Z and the file X, so the same point has both signs turned.
    let expected: Vec3 = bind.transform_point3(Vec3::new(-1.0, 2.0, -3.0)) * Vec3::new(-1.0, 1.0, -1.0);

    assert!(
      written
        .transform_point3(Vec3::new(1.0, 2.0, 3.0))
        .abs_diff_eq(expected, 1e-5),
      "bone {joint} is not in the space of the mesh"
    );
    assert!(
      (written * Mat4::from_cols_array(inverse)).abs_diff_eq(Mat4::IDENTITY, 1e-6),
      "bone {joint} does not undo its bind"
    );
  }

  Ok(())
}

#[test]
fn names_a_material_by_texture_and_shader_and_shares_it() -> XrfResult {
  let model: ImportedModel = import(
    "materials",
    &[
      PartFixture::new("WPN\\Gun", "models\\Model"),
      PartFixture::new("wpn\\gun", "models\\model"),
      PartFixture::new("wpn\\gun", "models\\model_aref"),
      PartFixture::new("wpn\\lost", "models\\model"),
    ],
  )?;
  let (document, _) = read(&model);
  let names: Vec<&Value> = document["materials"]
    .as_array()
    .expect("expect materials")
    .iter()
    .map(|it| &it["name"])
    .collect();

  assert_eq!(
    names,
    [
      "wpn\\gun\\models.model",
      "wpn\\gun\\models.model_aref",
      "wpn\\lost\\models.model",
      "hit_shape"
    ]
  );
  assert_eq!(document["images"].as_array().map(Vec::len), Some(1));
  assert_eq!(document["images"][0]["uri"], "../../textures/wpn/gun.dds");
  assert_eq!(
    document["materials"][2]["pbrMetallicRoughness"].get("baseColorTexture"),
    None
  );
  assert_eq!(model.path.as_str(), "meshes\\weapons\\gun.glb");
  assert_eq!(model.textures[0].get_logical_path().as_str(), "textures\\wpn\\gun.dds");
  assert_eq!(model.missing_textures, ["wpn\\lost"]);

  Ok(())
}

#[test]
fn names_a_bone_once_a_vertex_and_leaves_unused_links_at_zero() -> XrfResult {
  let model: ImportedModel = import(
    "links",
    &[PartFixture {
      links: links(&[(2, 0.25), (1, 0.5), (2, 0.25)]),
      ..PartFixture::new("wpn\\gun", "models\\model")
    }],
  )?;
  let (document, buffer) = read(&model);
  let attributes: &Value = &document["meshes"][0]["primitives"][0]["attributes"];
  let view: usize = index(&document["accessors"][index(&attributes["JOINTS_0"])]["bufferView"]);
  let start: usize = index(&document["bufferViews"][view]["byteOffset"]);

  assert_eq!(buffer[start..start + 8], [2, 0, 1, 0, 0, 0, 0, 0]);
  assert_eq!(
    read_floats(&document, buffer, &attributes["WEIGHTS_0"])[..4],
    [0.5, 0.5, 0.0, 0.0]
  );

  Ok(())
}

#[test]
fn zeroes_texture_coordinates_that_are_not_numbers_and_counts_them() -> XrfResult {
  let model: ImportedModel = import(
    "repaired",
    &[PartFixture {
      last_uv: [f32::NAN, 0.5],
      ..PartFixture::new("wpn\\gun", "models\\model")
    }],
  )?;
  let (document, buffer) = read(&model);
  let attributes: &Value = &document["meshes"][0]["primitives"][0]["attributes"];

  assert_eq!(
    read_floats(&document, buffer, &attributes["TEXCOORD_0"]),
    [0.0, 0.0, 0.0, 0.0, 1.0, 0.0]
  );
  assert_eq!(model.repaired_vertices, 2);

  Ok(())
}

#[test]
fn refuses_a_part_it_cannot_take_whole() -> XrfResult {
  let error: String = get_error(import(
    "normal",
    &[
      PartFixture::new("wpn\\gun", "models\\model"),
      PartFixture {
        normal: Vector3d::ZERO,
        ..PartFixture::new("wpn\\gun", "models\\model")
      },
    ],
  ));

  assert!(
    error.contains("Part 1") && error.contains("normal without a direction"),
    "{error}"
  );

  let error: String = get_error(import(
    "bone",
    &[PartFixture {
      links: links(&[(9, 1.0)]),
      ..PartFixture::new("wpn\\gun", "models\\model")
    }],
  ));

  assert!(error.contains("skinned to bone 9"), "{error}");

  let error: String = get_error(import("texture", &[PartFixture::new("", "models\\model")]));

  assert!(error.contains("names no texture and shader"), "{error}");

  Ok(())
}

#[test]
fn places_a_hit_shape_where_the_drawn_bone_holds_it() -> XrfResult {
  let parts: [PartFixture; 1] = [PartFixture::new("wpn\\gun", "models\\model")];
  let model: ImportedModel = import("shape", &parts)?;
  let (document, _) = read(&model);
  let place = |node: usize| {
    Mat4::from_rotation_translation(
      Quat::from_array(floats(&document["nodes"][node]["rotation"])),
      Vec3::from_array(floats(&document["nodes"][node]["translation"])),
    )
  };
  let drawn: Vec<VisualBone> = VisualPacker::pack(&OgfFile::read_from_bytes(PartFixture::render_model(&parts)?)?)
    .description
    .bones;
  let bind: &VisualTransform = drawn[2].bind_transform.as_ref().expect("expect a bind pose");
  // The renderer's space has Z the other way from X-Ray's, and the file's X and Z the other way from the renderer's.
  let center: Vec3 =
    Vec3::from(bind.i) * 0.4 + Vec3::from(bind.j) * 0.5 - Vec3::from(bind.k) * 0.6 + Vec3::from(bind.c);
  let written: Vec3 = (place(1) * place(3) * place(0)).transform_point3(Vec3::ZERO);

  assert!(
    written.abs_diff_eq(center * Vec3::new(-1.0, 1.0, -1.0), 1e-6),
    "expect {center} turned, got {written}"
  );

  Ok(())
}
