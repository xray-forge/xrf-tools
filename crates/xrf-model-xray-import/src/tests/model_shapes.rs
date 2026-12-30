use xray_ogf::OgfBoneIkData;
use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_skeleton::SkeletonBoneShapeKind;
use xrf_gltf::GltfBuilder;
use xrf_math::Vector3d;
use xrf_visual::VisualBone;

use crate::definition::model_bones::ModelBones;
use crate::hit_shape::model_shapes::ModelShapes;

#[test]
fn names_the_bones_whose_shape_is_left_out_but_not_those_without_one() {
  let names: [&str; 3] = ["root", "jaw", "head"];
  let kinds: [SkeletonBoneShapeKind; 3] = [
    SkeletonBoneShapeKind::None,
    SkeletonBoneShapeKind::Unknown(62),
    SkeletonBoneShapeKind::Sphere,
  ];
  let bones: Vec<VisualBone> = names
    .into_iter()
    .map(|name| VisualBone {
      name: name.to_owned(),
      parent: String::new(),
      parent_index: None,
      bind_transform: None,
    })
    .collect();
  let binds: Vec<OgfBoneIkData> = kinds
    .into_iter()
    .map(|kind| {
      let mut bind: OgfBoneIkData = OgfSkeletonFixture::render_bind(Vector3d::ZERO, Vector3d::ZERO);

      bind.shape.kind = kind;
      bind.shape.sphere.radius = 0.5;
      bind
    })
    .collect();
  let shapes: ModelShapes = ModelShapes::push_into(&mut GltfBuilder::new("test"), &ModelBones::new(&bones), &binds);

  assert_eq!(
    shapes.nodes.iter().map(Option::is_some).collect::<Vec<bool>>(),
    [false, false, true]
  );
  assert_eq!(shapes.skipped, ["jaw"]);
  assert_eq!(shapes.count(), 1);
}
