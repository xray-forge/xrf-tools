use xray_ogf::OgfBoneIkData;
use xray_skeleton::SkeletonBoneShapeKind;
use xrf_gltf::GltfBuilder;
use xrf_gltf::json::material::{AlphaMode, PbrBaseColorFactor, PbrMetallicRoughness, StrengthFactor};
use xrf_gltf::json::mesh::{Mode, Primitive, Semantic};
use xrf_gltf::json::scene::UnitQuaternion;
use xrf_gltf::json::validation::Checked;
use xrf_gltf::json::{Index, Material, Mesh, Node};

use crate::definition::model_bones::ModelBones;
use crate::hit_shape::hit_shape::HitShape;

/// Hit shapes of a model as nodes of its document.
#[derive(Debug, Default)]
pub(crate) struct ModelShapes {
  /// Node of each bone's shape, in the bones' order.
  pub(crate) nodes: Vec<Option<Index<Node>>>,
  /// Bones whose shape is of no kind the engine knows, or describes none.
  pub(crate) skipped: Vec<String>,
}

impl ModelShapes {
  /// Material of every shape: seen through, so that a shape does not hide the model.
  const MATERIAL: &'static str = "hit_shape";
  const COLOR: [f32; 4] = [0.1, 0.8, 0.4, 0.25];

  /// Adds the shape of each of `bones` to a document, named after its kind and its bone. `binds` has one record a bone.
  pub(crate) fn push_into(builder: &mut GltfBuilder, bones: &ModelBones<'_>, binds: &[OgfBoneIkData]) -> Self {
    let mut shapes: Self = Self::default();
    let mut material: Option<Index<Material>> = None;

    for (bone, bind) in bones.names.iter().zip(binds) {
      let shape: Option<HitShape> = HitShape::read(&bind.shape);

      if shape.is_none() && bind.shape.kind != SkeletonBoneShapeKind::None {
        shapes.skipped.push(bone.clone());
      }

      shapes.nodes.push(shape.map(|it| {
        let material: Index<Material> = *material.get_or_insert_with(|| Self::push_material(builder));

        Self::push_node(builder, &it, bone, material)
      }));
    }

    shapes
  }

  /// Returns how many shapes were added.
  pub(crate) fn count(&self) -> usize {
    self.nodes.iter().flatten().count()
  }

  /// Adds a shape as a node with a mesh of its own, since an editor cannot resize one of two that share a mesh.
  fn push_node(builder: &mut GltfBuilder, shape: &HitShape, bone: &str, material: Index<Material>) -> Index<Node> {
    let name: String = format!("{}{bone}", shape.prefix);
    let primitive: Primitive = Primitive {
      attributes: [(
        Checked::Valid(Semantic::Positions),
        builder.push_positions(&shape.mesh.positions),
      )]
      .into(),
      extensions: None,
      extras: Default::default(),
      indices: Some(builder.push_indices(&shape.mesh.indices)),
      material: Some(material),
      mode: Checked::Valid(Mode::Triangles),
      targets: None,
    };
    let mesh: Index<Mesh> = builder.push(Mesh {
      extensions: None,
      extras: Default::default(),
      name: Some(name.clone()),
      primitives: vec![primitive],
      weights: None,
    });

    builder.push(Node {
      mesh: Some(mesh),
      name: Some(name),
      rotation: Some(UnitQuaternion(shape.rotation.to_array())),
      translation: Some(shape.translation.to_array()),
      ..Node::default()
    })
  }

  fn push_material(builder: &mut GltfBuilder) -> Index<Material> {
    builder.push(Material {
      name: Some(Self::MATERIAL.to_owned()),
      alpha_mode: Checked::Valid(AlphaMode::Blend),
      pbr_metallic_roughness: PbrMetallicRoughness {
        base_color_factor: PbrBaseColorFactor(Self::COLOR),
        metallic_factor: StrengthFactor(0.0),
        ..PbrMetallicRoughness::default()
      },
      ..Material::default()
    })
  }
}
