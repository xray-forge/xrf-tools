use std::borrow::Cow;

use gltf::binary::{Glb, Header};
use gltf::json::accessor::{ComponentType, GenericComponentType, Type};
use gltf::json::buffer::{Target, View};
use gltf::json::validation::{Checked, USize64};
use gltf::json::{Accessor, Asset, Buffer, Index, Node, Root, Scene, Value};
use xrf_error::{XrfError, XrfResult};

/// Collects a document and its one buffer, and writes them as a `.glb`.
pub struct GltfBuilder {
  root: Root,
  buffer: Vec<u8>,
}

impl GltfBuilder {
  /// Boundary every array starts at: the largest component is four bytes.
  const ALIGNMENT: usize = 4;

  /// Creates an empty document that names `generator` as the tool that wrote it.
  pub fn new(generator: &str) -> Self {
    Self {
      root: Root {
        asset: Asset {
          generator: Some(generator.to_owned()),
          ..Asset::default()
        },
        ..Root::default()
      },
      buffer: Vec::new(),
    }
  }

  /// Adds an object to its list in the document.
  pub fn push<T>(&mut self, value: T) -> Index<T>
  where
    Root: AsMut<Vec<T>>,
  {
    self.root.push(value)
  }

  /// Returns how many nodes the document has, which is the index of the next one.
  pub fn count_nodes(&self) -> usize {
    self.root.nodes.len()
  }

  /// Stores vertex positions, with the bounds the format asks of them.
  pub fn push_positions(&mut self, positions: &[[f32; 3]]) -> Index<Accessor> {
    let mut min: [f32; 3] = [f32::INFINITY; 3];
    let mut max: [f32; 3] = [f32::NEG_INFINITY; 3];

    for position in positions {
      for axis in 0..3 {
        min[axis] = min[axis].min(position[axis]);
        max[axis] = max[axis].max(position[axis]);
      }
    }

    let accessor: Index<Accessor> =
      self.push_array(positions, ComponentType::F32, Type::Vec3, Some(Target::ArrayBuffer));
    let stored: &mut Accessor = &mut self.root.accessors[accessor.value()];

    stored.min = Some(Value::from(min.to_vec()));
    stored.max = Some(Value::from(max.to_vec()));

    accessor
  }

  /// Stores vertex normals, each of unit length.
  pub fn push_normals(&mut self, normals: &[[f32; 3]]) -> Index<Accessor> {
    self.push_array(normals, ComponentType::F32, Type::Vec3, Some(Target::ArrayBuffer))
  }

  /// Stores texture coordinates, whose origin is the image's upper left corner.
  pub fn push_texture_coordinates(&mut self, coordinates: &[[f32; 2]]) -> Index<Accessor> {
    self.push_array(coordinates, ComponentType::F32, Type::Vec2, Some(Target::ArrayBuffer))
  }

  /// Stores the joints of each vertex, as indices into its skin's list.
  pub fn push_joints(&mut self, joints: &[[u16; 4]]) -> Index<Accessor> {
    self.push_array(joints, ComponentType::U16, Type::Vec4, Some(Target::ArrayBuffer))
  }

  /// Stores the weights of each vertex's joints, which sum to one.
  pub fn push_weights(&mut self, weights: &[[f32; 4]]) -> Index<Accessor> {
    self.push_array(weights, ComponentType::F32, Type::Vec4, Some(Target::ArrayBuffer))
  }

  /// Stores triangle indices.
  pub fn push_indices(&mut self, indices: &[u16]) -> Index<Accessor> {
    self.push_array(
      indices,
      ComponentType::U16,
      Type::Scalar,
      Some(Target::ElementArrayBuffer),
    )
  }

  /// Stores one matrix per joint of a skin, column by column.
  pub fn push_inverse_bind_matrices(&mut self, matrices: &[[f32; 16]]) -> Index<Accessor> {
    self.push_array(matrices, ComponentType::F32, Type::Mat4, None)
  }

  /// Writes the file, with `root` as the one node of its scene.
  ///
  /// # Errors
  ///
  /// Returns an error when the document does not serialize, or the file would pass the format's 4 GiB.
  pub fn into_glb(mut self, root: Index<Node>) -> XrfResult<Vec<u8>> {
    let scene: Index<Scene> = self.root.push(Scene {
      extensions: None,
      extras: Default::default(),
      name: None,
      nodes: vec![root],
    });

    self.root.scene = Some(scene);

    if !self.buffer.is_empty() {
      self.root.push(Buffer {
        byte_length: USize64::from(self.buffer.len()),
        name: None,
        uri: None,
        extensions: None,
        extras: Default::default(),
      });
    }

    let json: Vec<u8> = serde_json::to_vec(&self.root)
      .map_err(|error| XrfError::invalid(format!("Failed to serialize a glTF document: {error}")))?;

    // The container stores its length in 32 bits; what it adds to the two chunks is under 64 bytes.
    if u32::try_from(json.len() + self.buffer.len() + 64).is_err() {
      return Err(XrfError::invalid("A glTF file cannot hold more than 4 GiB"));
    }

    Glb {
      header: Header {
        magic: *b"glTF",
        version: 2,
        length: 0,
      },
      json: Cow::Owned(json),
      bin: (!self.buffer.is_empty()).then_some(Cow::Owned(self.buffer)),
    }
    .to_vec()
    .map_err(|error| XrfError::invalid(format!("Failed to write a glTF file: {error}")))
  }

  /// Appends one array to the buffer, with the view and the accessor that describe it.
  fn push_array<T: bytemuck::NoUninit>(
    &mut self,
    values: &[T],
    component: ComponentType,
    kind: Type,
    target: Option<Target>,
  ) -> Index<Accessor> {
    self
      .buffer
      .resize(self.buffer.len().next_multiple_of(Self::ALIGNMENT), 0);

    let bytes: &[u8] = bytemuck::cast_slice(values);
    let view: Index<View> = self.root.push(View {
      // The file's one buffer, which `into_glb` declares.
      buffer: Index::new(0),
      byte_length: USize64::from(bytes.len()),
      byte_offset: Some(USize64::from(self.buffer.len())),
      byte_stride: None,
      name: None,
      target: target.map(Checked::Valid),
      extensions: None,
      extras: Default::default(),
    });

    self.buffer.extend_from_slice(bytes);

    self.root.push(Accessor {
      buffer_view: Some(view),
      byte_offset: None,
      count: USize64::from(values.len()),
      component_type: Checked::Valid(GenericComponentType(component)),
      extensions: None,
      extras: Default::default(),
      type_: Checked::Valid(kind),
      min: None,
      max: None,
      name: None,
      normalized: false,
      sparse: None,
    })
  }
}
