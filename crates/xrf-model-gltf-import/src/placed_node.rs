use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::{Node, Scene};
use xrf_math::glam::{DAffine3, DMat3, DVec3};
use xrf_model_definition::HitShapeKind;

/// Node of a glTF scene and where it stands in it.
pub(crate) struct PlacedNode<'a> {
  pub(crate) node: Node<'a>,
  /// Place of its parent in the list of the scene's nodes, or `None` for a node at the top.
  pub(crate) parent: Option<usize>,
  /// Transform from the node's own space to the scene's.
  pub(crate) place: DAffine3,
}

impl<'a> PlacedNode<'a> {
  /// Lists the nodes of a scene in their order, a parent before its children.
  ///
  /// # Errors
  ///
  /// Returns an error for a node that is in the scene twice.
  pub(crate) fn list_scene(scene: &Scene<'a>) -> XrfResult<Vec<Self>> {
    let mut waiting: Vec<Self> = scene
      .nodes()
      .map(|it| Self::new(it, None, &DAffine3::IDENTITY))
      .collect();
    let mut seen: HashSet<usize> = HashSet::default();
    let mut nodes: Vec<Self> = Vec::new();

    // Taken from the end, so that nodes come in their order.
    waiting.reverse();

    while let Some(placed) = waiting.pop() {
      // The format wants a tree, and nodes that go round would never end.
      if !seen.insert(placed.node.index()) {
        return Err(placed.refuse("is in the scene twice"));
      }

      let children: usize = waiting.len();

      waiting.extend(
        placed
          .node
          .children()
          .map(|it| Self::new(it, Some(nodes.len()), &placed.place)),
      );
      waiting[children..].reverse();
      nodes.push(placed);
    }

    Ok(nodes)
  }

  /// Places a node in the space that `above` leads from.
  fn new(node: Node<'a>, parent: Option<usize>, above: &DAffine3) -> Self {
    let [x, y, z, origin]: [DVec3; 4] = node
      .transform()
      .matrix()
      .map(|[x, y, z, _]| DVec3::new(x.into(), y.into(), z.into()));

    Self {
      node,
      parent,
      place: *above
        * DAffine3 {
          matrix3: DMat3::from_cols(x, y, z),
          translation: origin,
        },
    }
  }

  /// Returns whether the node shows a hit shape, and is not drawn. A bone may have such a name for reasons of its own.
  pub(crate) fn is_hit_shape(&self) -> bool {
    self.get_name().starts_with(HitShapeKind::PREFIX) && self.node.mesh().is_some()
  }

  /// Returns the name as messages show it.
  pub(crate) fn get_name(&self) -> &'a str {
    self.node.name().unwrap_or("a node without a name")
  }

  /// Creates the error for a node that is at fault, with it as the subject of `reason`.
  pub(crate) fn refuse(&self, reason: impl std::fmt::Display) -> XrfError {
    XrfError::invalid(format!("{} {reason}", self.get_name()))
  }
}
