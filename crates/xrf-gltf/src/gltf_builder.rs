use gltf::json::accessor::{ComponentType, GenericComponentType, Type};
use gltf::json::buffer::View;
use gltf::json::validation::{Checked, USize64};
use gltf::json::{Accessor, Asset, Buffer, Index, Node, Root, Scene, Value};
use xrf_error::XrfResult;

use crate::array_usage::ArrayUsage;
use crate::gltf_buffer_file::GltfBufferFile;
use crate::gltf_content::GltfContent;
use crate::gltf_format::GltfFormat;
use crate::gltf_uri::format_uri;

/// Collects a document and its one buffer, and writes them as a glTF file.
pub struct GltfBuilder {
  root: Root,
  buffer: Vec<u8>,
  /// Contents of the last view.
  last_usage: Option<ArrayUsage>,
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
      last_usage: None,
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
      self.push_array(positions, ComponentType::F32, Type::Vec3, ArrayUsage::VertexAttribute);
    let stored: &mut Accessor = &mut self.root.accessors[accessor.value()];

    stored.min = Some(Value::from(min.to_vec()));
    stored.max = Some(Value::from(max.to_vec()));

    accessor
  }

  /// Stores vertex normals, each of unit length.
  pub fn push_normals(&mut self, normals: &[[f32; 3]]) -> Index<Accessor> {
    self.push_array(normals, ComponentType::F32, Type::Vec3, ArrayUsage::VertexAttribute)
  }

  /// Stores texture coordinates, whose origin is the image's upper left corner.
  pub fn push_texture_coordinates(&mut self, coordinates: &[[f32; 2]]) -> Index<Accessor> {
    self.push_array(coordinates, ComponentType::F32, Type::Vec2, ArrayUsage::VertexAttribute)
  }

  /// Stores the joints of each vertex, as indices into its skin's list.
  pub fn push_joints(&mut self, joints: &[[u16; 4]]) -> Index<Accessor> {
    self.push_array(joints, ComponentType::U16, Type::Vec4, ArrayUsage::VertexAttribute)
  }

  /// Stores the weights of each vertex's joints, which sum to one.
  pub fn push_weights(&mut self, weights: &[[f32; 4]]) -> Index<Accessor> {
    self.push_array(weights, ComponentType::F32, Type::Vec4, ArrayUsage::VertexAttribute)
  }

  /// Stores triangle indices.
  pub fn push_indices(&mut self, indices: &[u16]) -> Index<Accessor> {
    self.push_array(indices, ComponentType::U16, Type::Scalar, ArrayUsage::Indices)
  }

  /// Stores one matrix per joint of a skin, column by column.
  pub fn push_inverse_bind_matrices(&mut self, matrices: &[[f32; 16]]) -> Index<Accessor> {
    self.push_array(
      matrices,
      ComponentType::F32,
      Type::Mat4,
      ArrayUsage::InverseBindMatrices,
    )
  }

  /// Stores the times of a clip's keys in seconds, ascending from zero or later.
  pub fn push_key_times(&mut self, times: &[f32]) -> Index<Accessor> {
    let accessor: Index<Accessor> = self.push_array(times, ComponentType::F32, Type::Scalar, ArrayUsage::Keys);
    let stored: &mut Accessor = &mut self.root.accessors[accessor.value()];

    // The bounds the format asks of them.
    stored.min = times.first().map(|it| Value::from(vec![*it]));
    stored.max = times.last().map(|it| Value::from(vec![*it]));

    accessor
  }

  /// Stores the rotation keys of a node: unit quaternions, each component as a share of [`i16::MAX`].
  pub fn push_key_rotations(&mut self, rotations: &[[i16; 4]]) -> Index<Accessor> {
    let accessor: Index<Accessor> = self.push_array(rotations, ComponentType::I16, Type::Vec4, ArrayUsage::Keys);

    self.root.accessors[accessor.value()].normalized = true;

    accessor
  }

  /// Stores the translation keys of a node.
  pub fn push_key_translations(&mut self, translations: &[[f32; 3]]) -> Index<Accessor> {
    self.push_array(translations, ComponentType::F32, Type::Vec3, ArrayUsage::Keys)
  }

  /// Returns the document so far, without its buffer and its scene.
  pub fn get_document(&self) -> &Root {
    &self.root
  }

  /// Returns the arrays so far.
  pub fn get_buffer(&self) -> &[u8] {
    &self.buffer
  }

  /// Writes the file, with `root` as the one node of its scene. A text keeps its arrays beside it in `<name>.bin`.
  ///
  /// # Errors
  ///
  /// Returns an error when the document does not serialize, or a `.glb` would pass the format's 4 GiB.
  pub fn into_content(mut self, root: Index<Node>, format: GltfFormat, name: &str) -> XrfResult<GltfContent> {
    let scene: Index<Scene> = self.root.push(Scene {
      extensions: None,
      extras: Default::default(),
      name: None,
      nodes: vec![root],
    });

    self.root.scene = Some(scene);

    if self.buffer.is_empty() {
      return GltfContent::write(&self.root, None, format);
    }

    let path: Option<String> = (format == GltfFormat::Text).then(|| format!("{name}.{}", GltfFormat::BUFFER_EXTENSION));

    self.root.push(Buffer {
      byte_length: USize64::from(self.buffer.len()),
      name: None,
      uri: path.as_deref().map(format_uri),
      extensions: None,
      extras: Default::default(),
    });

    match path {
      Some(path) => Ok(GltfContent {
        buffer: Some(GltfBufferFile {
          path,
          bytes: self.buffer,
        }),
        ..GltfContent::write(&self.root, None, format)?
      }),
      None => GltfContent::write(&self.root, Some(self.buffer), format),
    }
  }

  /// Appends one array to the buffer, with the accessor that describes it.
  ///
  /// Arrays of keys that follow each other share a view. A clip has hundreds of short ones, whose views would outweigh
  /// them.
  fn push_array<T: bytemuck::NoUninit>(
    &mut self,
    values: &[T],
    component: ComponentType,
    kind: Type,
    usage: ArrayUsage,
  ) -> Index<Accessor> {
    self
      .buffer
      .resize(self.buffer.len().next_multiple_of(Self::ALIGNMENT), 0);

    let start: u64 = self.buffer.len() as u64;

    self.buffer.extend_from_slice(bytemuck::cast_slice(values));

    let end: u64 = self.buffer.len() as u64;
    let shared: Option<u64> = match self.root.buffer_views.last_mut() {
      Some(last) if usage == ArrayUsage::Keys && self.last_usage == Some(usage) => {
        let first: u64 = last.byte_offset.map_or(0, |it| it.0);

        last.byte_length = USize64(end - first);

        Some(start - first)
      }
      _ => None,
    };

    self.last_usage = Some(usage);

    if shared.is_none() {
      self.root.push(View {
        // The file's one buffer, which `into_content` declares.
        buffer: Index::new(0),
        byte_length: USize64(end - start),
        byte_offset: Some(USize64(start)),
        byte_stride: None,
        name: None,
        target: usage.get_target().map(Checked::Valid),
        extensions: None,
        extras: Default::default(),
      });
    }

    let view: Index<View> = Index::new(self.root.buffer_views.len() as u32 - 1);

    self.root.push(Accessor {
      buffer_view: Some(view),
      byte_offset: shared.map(USize64),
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
