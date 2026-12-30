use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfBuilder;
use xrf_gltf::json::scene::UnitQuaternion;
use xrf_gltf::json::{Accessor, Index, Node, Skin};
use xrf_math::glam::{DAffine3, DMat4, DQuat, DVec3, Mat4};
use xrf_visual::VisualBone;

use crate::definition::model_bones::ModelBones;
use crate::model_space::ModelSpace;

/// Bones of a model as nodes of its document, and the skin that lists them.
pub(crate) struct ModelSkeleton {
  /// Bones without a parent.
  pub(crate) roots: Vec<Index<Node>>,
  /// Skin over every bone in the file's order, or `None` for a model without bones.
  pub(crate) skin: Option<Index<Skin>>,
  /// Node of the first bone; the others follow in the file's order.
  first: u32,
}

impl ModelSkeleton {
  /// Adds `bones` to a document, each under its parent and over the node `shapes` has for it.
  ///
  /// # Errors
  ///
  /// Returns an error naming a bone that has no bind pose, a parent that is not there, or the name of an earlier bone.
  pub(crate) fn push_into(
    builder: &mut GltfBuilder,
    bones: &ModelBones<'_>,
    shapes: &[Option<Index<Node>>],
  ) -> XrfResult<Self> {
    if bones.sources.is_empty() {
      return Ok(Self {
        roots: Vec::new(),
        skin: None,
        first: 0,
      });
    }

    let binds: Vec<DAffine3> = Self::read_binds(bones.sources)?;
    let first: u32 = Self::push_nodes(builder, bones, &binds, shapes);
    let inverses: Vec<[f32; 16]> = binds
      .iter()
      .map(|it| DMat4::from(it.inverse()).as_mat4().to_cols_array())
      .collect();
    let inverse_bind_matrices: Index<Accessor> = builder.push_inverse_bind_matrices(&inverses);
    let skin: Index<Skin> = builder.push(Skin {
      extensions: None,
      extras: Default::default(),
      inverse_bind_matrices: Some(inverse_bind_matrices),
      joints: (0..bones.sources.len() as u32)
        .map(|it| Index::new(first + it))
        .collect(),
      name: None,
      skeleton: None,
    });

    Ok(Self {
      roots: Self::list_children(bones.sources, None, first),
      skin: Some(skin),
      first,
    })
  }

  /// Returns the node of the bone at `index`.
  pub(crate) fn get_node(&self, index: usize) -> Index<Node> {
    Index::new(self.first + index as u32)
  }

  /// Returns the bind pose of each bone in the model's space.
  ///
  /// # Errors
  ///
  /// Returns an error naming a bone that has no bind pose, a parent that is not there, or the name of an earlier bone.
  pub(crate) fn read_binds(bones: &[VisualBone]) -> XrfResult<Vec<DAffine3>> {
    let mut names: HashSet<String> = HashSet::default();

    // Clips find bones by name, and an editor renames the second of two.
    if let Some(bone) = bones.iter().find(|it| !names.insert(it.name.to_lowercase())) {
      return Err(XrfError::invalid(format!("Two bones are named '{}'", bone.name)));
    }

    if let Some(bone) = bones
      .iter()
      .find(|it| it.parent_index.is_none() && !it.parent.is_empty())
    {
      return Err(XrfError::invalid(format!(
        "Bone '{}' names the parent '{}', which the model does not have",
        bone.name, bone.parent
      )));
    }

    bones.iter().map(Self::read_bind).collect()
  }

  /// Adds a node per bone, in order, and returns the index of the first.
  fn push_nodes(
    builder: &mut GltfBuilder,
    bones: &ModelBones<'_>,
    binds: &[DAffine3],
    shapes: &[Option<Index<Node>>],
  ) -> u32 {
    let first: u32 = builder.count_nodes() as u32;

    for (index, bone) in bones.sources.iter().enumerate() {
      let local: DAffine3 = match bone.parent_index {
        Some(parent) => binds[parent as usize].inverse() * binds[index],
        None => binds[index],
      };
      let (_, rotation, translation): (DVec3, DQuat, DVec3) = local.to_scale_rotation_translation();
      let mut children: Vec<Index<Node>> = Self::list_children(bones.sources, Some(index as u32), first);

      children.extend(shapes.get(index).copied().flatten());

      builder.push(Node {
        children: (!children.is_empty()).then_some(children),
        name: Some(bones.names[index].clone()),
        rotation: Some(UnitQuaternion(rotation.normalize().as_quat().to_array())),
        translation: Some(translation.as_vec3().to_array()),
        ..Node::default()
      });
    }

    first
  }

  /// Returns the nodes of the bones under `parent`, or of the roots for `None`.
  fn list_children(bones: &[VisualBone], parent: Option<u32>, first: u32) -> Vec<Index<Node>> {
    (first..)
      .zip(bones)
      .filter(|(_, bone)| bone.parent_index == parent)
      .map(|(node, _)| Index::new(node))
      .collect()
  }

  /// Returns the bind pose of a bone in the model's space.
  fn read_bind(bone: &VisualBone) -> XrfResult<DAffine3> {
    bone
      .bind_transform
      .as_ref()
      .map(|it| DAffine3::from_mat4(Mat4::from_cols_array(&it.to_matrix()).as_dmat4()))
      .filter(DAffine3::is_finite)
      .map(ModelSpace::turn_transform)
      .ok_or_else(|| XrfError::invalid(format!("Bone '{}' has no bind pose", bone.name)))
  }
}
