use xrf_error::{XrfError, XrfResult};

use crate::tracer::bvh::bvh_tracer::BvhTracer;
use crate::tracer::bvh::bvh8_child::Bvh8Child;
use crate::tracer::bvh::bvh8_leaf::Bvh8Leaf;
use crate::tracer::bvh::bvh8_node::Bvh8Node;
use crate::triangle::triangle::Triangle;

impl BvhTracer {
  /// What a saved hierarchy is laid out as; a change to the layout or to how the hierarchy is built raises it, so a
  /// hierarchy saved before is refused and built again.
  pub const HIERARCHY_REVISION: u32 = 1;

  /// A saved hierarchy's counts: its revision, faces, nodes and leaves.
  const HEADER_BYTES: usize = 16;
  /// A node's planes, children and held slots, each in a block of its own.
  const PLANE_BYTES: usize = 4 * 6 * Bvh8Node::WIDTH;
  const CHILD_BYTES: usize = 4 * Bvh8Node::WIDTH;
  /// A leaf's faces, [`Self::NO_SAVED_FACE`] past its last.
  const LEAF_BYTES: usize = 4 * Bvh8Leaf::WIDTH;
  const NO_SAVED_FACE: u32 = u32::MAX;

  /// The hierarchy over the faces, for [`Self::restore_hierarchy`] to take back with the same triangles. The faces are
  /// left out, as their form is read again anyway: they would add 1.6 times its bytes. Each kind of field is one block,
  /// so a restore decodes a block in one pass.
  pub fn save_hierarchy(&self) -> Vec<u8> {
    let node_bytes: usize = Self::PLANE_BYTES + Self::CHILD_BYTES + 1;
    let mut bytes: Vec<u8> =
      Vec::with_capacity(Self::HEADER_BYTES + self.nodes.len() * node_bytes + self.leaves.len() * Self::LEAF_BYTES);
    let header: [u32; 4] = [
      Self::HIERARCHY_REVISION,
      self.triangles.len() as u32,
      self.nodes.len() as u32,
      self.leaves.len() as u32,
    ];

    bytes.extend(header.iter().flat_map(|value| value.to_le_bytes()));
    bytes.extend(
      self
        .nodes
        .iter()
        .flat_map(|node| node.planes.as_flattened().as_flattened())
        .flat_map(|plane| plane.to_le_bytes()),
    );
    bytes.extend(
      self
        .nodes
        .iter()
        .flat_map(|node| node.children)
        .flat_map(|child| child.to_bits().to_le_bytes()),
    );
    bytes.extend(self.nodes.iter().map(|node| node.held));

    for leaf in &self.leaves {
      let mut faces: [u32; Bvh8Leaf::WIDTH] = [Self::NO_SAVED_FACE; Bvh8Leaf::WIDTH];

      for (slot, face) in faces.iter_mut().zip(leaf.iter_faces()) {
        *slot = face;
      }

      bytes.extend(faces.iter().flat_map(|face| face.to_le_bytes()));
    }

    bytes
  }

  /// The tracer over `triangles` with the hierarchy [`Self::save_hierarchy`] saved over the same triangles, on the
  /// caller's thread. The hierarchy is checked whole before it is used: its length matches its counts before anything
  /// is allocated, each child a node holds lies within the tree and below that node, so every walk ends, and each face
  /// a leaf names is one of `triangles`. A hierarchy built over other triangles of the same count passes these checks
  /// and answers wrongly, so the caller keys it by its faces.
  ///
  /// # Errors
  ///
  /// Returns an error when the hierarchy is of another revision or of another face count, ends early or runs on, or
  /// names a child or face that does not exist.
  pub fn restore_hierarchy(triangles: Vec<Triangle>, bytes: &[u8]) -> XrfResult<Self> {
    let Some((header, body)) = bytes.split_first_chunk::<{ Self::HEADER_BYTES }>() else {
      return Err(Self::refuse("ends early"));
    };
    let [revision, face_count, node_count, leaf_count]: [u32; 4] = Self::decode(header);
    let (node_count, leaf_count): (usize, usize) = (node_count as usize, leaf_count as usize);

    XrfError::ensure(
      revision == Self::HIERARCHY_REVISION,
      "a saved tracer hierarchy is of another revision",
    )?;
    XrfError::ensure(
      face_count as usize == triangles.len(),
      "a saved tracer hierarchy is over another count of faces",
    )?;
    // A walk starts at the first node, which a tree of faces always has and an empty one never does.
    XrfError::ensure(
      (node_count == 0) == triangles.is_empty() && (node_count > 0 || leaf_count == 0),
      "a saved tracer hierarchy does not match its faces",
    )?;

    let length: Option<usize> = node_count
      .checked_mul(Self::PLANE_BYTES + Self::CHILD_BYTES + 1)
      .zip(leaf_count.checked_mul(Self::LEAF_BYTES))
      .and_then(|(nodes, leaves)| nodes.checked_add(leaves));

    match length {
      Some(length) if length == body.len() => {}
      Some(length) if length < body.len() => return Err(Self::refuse("runs on past its tree")),
      _ => return Err(Self::refuse("ends early")),
    }

    let (planes, rest): (&[u8], &[u8]) = body.split_at(node_count * Self::PLANE_BYTES);
    let (children, rest): (&[u8], &[u8]) = rest.split_at(node_count * Self::CHILD_BYTES);
    let (held, faces): (&[u8], &[u8]) = rest.split_at(node_count);
    // Sized up front, as the length matched the counts: collecting into a result cannot tell its length, and grew a
    // large level's leaves by copying them several times.
    let mut nodes: Vec<Bvh8Node> = Vec::with_capacity(node_count);
    let mut leaves: Vec<Bvh8Leaf> = Vec::with_capacity(leaf_count);

    for (place, ((planes, children), held)) in planes
      .as_chunks::<{ Self::PLANE_BYTES }>()
      .0
      .iter()
      .zip(children.as_chunks::<{ Self::CHILD_BYTES }>().0)
      .zip(held)
      .enumerate()
    {
      nodes.push(Self::restore_node(
        place, planes, children, *held, node_count, leaf_count,
      )?);
    }

    for faces in faces.as_chunks::<{ Self::LEAF_BYTES }>().0 {
      leaves.push(Self::restore_leaf(&triangles, faces)?);
    }

    Ok(Self {
      triangles,
      nodes,
      leaves,
    })
  }

  /// The node at `place` of a tree of `node_count` nodes and `leaf_count` leaves.
  fn restore_node(
    place: usize,
    planes: &[u8],
    children: &[u8],
    held: u8,
    node_count: usize,
    leaf_count: usize,
  ) -> XrfResult<Bvh8Node> {
    let mut node: Bvh8Node = Bvh8Node {
      planes: [[[0.0; Bvh8Node::WIDTH]; 2]; 3],
      children: Self::decode::<{ Bvh8Node::WIDTH }>(children).map(Bvh8Child::from_bits),
      held,
    };

    for (plane, bits) in node
      .planes
      .as_flattened_mut()
      .as_flattened_mut()
      .iter_mut()
      .zip(Self::decode::<{ 6 * Bvh8Node::WIDTH }>(planes))
    {
      *plane = f32::from_bits(bits);
    }

    for (slot, child) in node.children.iter().enumerate() {
      let is_valid: bool = if child.is_leaf() {
        child.get_place() < leaf_count
      } else {
        child.get_place() > place && child.get_place() < node_count
      };

      XrfError::ensure(
        held & (1 << slot) == 0 || is_valid,
        "a saved tracer hierarchy names a child outside its tree",
      )?;
    }

    Ok(node)
  }

  /// The leaf of the faces `faces` names among `triangles`.
  fn restore_leaf(triangles: &[Triangle], faces: &[u8]) -> XrfResult<Bvh8Leaf> {
    let faces: [u32; Bvh8Leaf::WIDTH] = Self::decode(faces);
    let count: usize = faces
      .iter()
      .position(|face| *face == Self::NO_SAVED_FACE)
      .unwrap_or(faces.len());
    let (held, past): (&[u32], &[u32]) = faces.split_at(count);

    XrfError::ensure(
      held.iter().all(|face| (*face as usize) < triangles.len())
        && past.iter().all(|face| *face == Self::NO_SAVED_FACE),
      "a saved tracer hierarchy names a face it does not hold",
    )?;

    Ok(Bvh8Leaf::new(triangles, held))
  }

  /// The `N` little-endian numbers that open `bytes`, which holds at least them.
  fn decode<const N: usize>(bytes: &[u8]) -> [u32; N] {
    let mut values: [u32; N] = [0; N];

    for (value, word) in values.iter_mut().zip(bytes.as_chunks::<4>().0) {
      *value = u32::from_le_bytes(*word);
    }

    values
  }

  fn refuse(reason: &str) -> XrfError {
    XrfError::invalid(format!("a saved tracer hierarchy {reason}"))
  }
}
