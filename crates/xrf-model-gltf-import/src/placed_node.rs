use xrf_gltf::Node;
use xrf_math::glam::{DAffine3, DMat3, DVec3};

/// Node of a glTF scene and where it stands in it.
pub(crate) struct PlacedNode<'a> {
  pub(crate) node: Node<'a>,
  /// Transform from the node's own space to the scene's.
  pub(crate) place: DAffine3,
}

impl<'a> PlacedNode<'a> {
  /// Places a node in the space that `parent` leads from.
  pub(crate) fn new(node: Node<'a>, parent: &DAffine3) -> Self {
    let [x, y, z, origin]: [DVec3; 4] = node
      .transform()
      .matrix()
      .map(|[x, y, z, _]| DVec3::new(x.into(), y.into(), z.into()));

    Self {
      node,
      place: *parent
        * DAffine3 {
          matrix3: DMat3::from_cols(x, y, z),
          translation: origin,
        },
    }
  }

  /// Returns the name as messages show it.
  pub(crate) fn get_name(&self) -> &'a str {
    self.node.name().unwrap_or("a node without a name")
  }
}
