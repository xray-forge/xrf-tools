use xrf_error::XrfResult;
use xrf_gltf::json::mesh::{Mode, Primitive, Semantic};
use xrf_gltf::json::validation::Checked;
use xrf_gltf::json::{Accessor, Index, Mesh, Node, Skin};
use xrf_gltf::{GltfBuilder, GltfContent, GltfFormat};
use xrf_model_definition::HitShapeKind;

use crate::fixtures::gltf_clip_fixture::GltfClipFixture;
use crate::fixtures::gltf_part_fixture::GltfPartFixture;

/// Model of a part on two bones: `body`, and `lid` a metre above it. Its skin lists the lid first.
pub struct GltfRiggedFixture {
  /// Node that the bones and the part are under, as editors write one.
  pub armature: Node,
  pub body: Node,
  pub lid: Node,
  pub part: GltfPartFixture,
  /// Inverse of the place that the part was bound to each bone in, the lid first.
  pub inverse_binds: [[f32; 16]; 2],
  /// Hit shapes on the lid. The mesh of each fills 2 by 4 by 6 metres, as the kind its name tells would, so a round one
  /// needs a scale.
  pub shapes: Vec<Node>,
  pub clips: Vec<GltfClipFixture>,
}

impl Default for GltfRiggedFixture {
  fn default() -> Self {
    let part: GltfPartFixture = GltfPartFixture::default();

    Self {
      armature: Node::default(),
      body: Node {
        name: Some(String::from("body")),
        ..Node::default()
      },
      lid: Node {
        name: Some(String::from("lid")),
        translation: Some([0.0, 1.0, 0.0]),
        ..Node::default()
      },
      part: GltfPartFixture {
        joints: Some([[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]]),
        weights: [[1.0, 0.0, 0.0, 0.0], [0.25, 0.75, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]],
        ..part
      },
      inverse_binds: [Self::invert_bind(1.0, 1.0), Self::invert_bind(1.0, 0.0)],
      shapes: Vec::new(),
      clips: Vec::new(),
    }
  }
}

impl GltfRiggedFixture {
  /// Creates the inverse of a place `height` metres up at `scale`.
  pub fn invert_bind(scale: f32, height: f32) -> [f32; 16] {
    let size: f32 = scale.recip();

    [
      size,
      0.0,
      0.0,
      0.0,
      0.0,
      size,
      0.0,
      0.0,
      0.0,
      0.0,
      size,
      0.0,
      0.0,
      -height * size,
      0.0,
      1.0,
    ]
  }

  /// Adds the model to a document and returns the node of its armature.
  pub fn push_into(self, builder: &mut GltfBuilder) -> Index<Node> {
    let shapes: Vec<Index<Node>> = self
      .shapes
      .into_iter()
      .map(|node| Self::push_shape(builder, node))
      .collect();
    let lid: Index<Node> = builder.push(Node {
      children: (!shapes.is_empty()).then_some(shapes),
      ..self.lid
    });
    let body: Index<Node> = builder.push(Node {
      children: Some(vec![lid]),
      ..self.body
    });
    let inverse_binds: Index<Accessor> = builder.push_inverse_bind_matrices(&self.inverse_binds);
    let skin: Index<Skin> = builder.push(Skin {
      extensions: None,
      extras: Default::default(),
      inverse_bind_matrices: Some(inverse_binds),
      joints: vec![lid, body],
      name: None,
      skeleton: None,
    });
    let part: Index<Node> = GltfPartFixture {
      node: Node {
        skin: Some(skin),
        ..self.part.node
      },
      ..self.part
    }
    .push_into(builder);

    for clip in self.clips {
      clip.push_into(builder, &[body, lid, part]);
    }

    builder.push(Node {
      children: Some(vec![part, body]),
      ..self.armature
    })
  }

  fn push_shape(builder: &mut GltfBuilder, node: Node) -> Index<Node> {
    let points: &[[f32; 3]] = match node.name.as_deref().and_then(HitShapeKind::find_by_name) {
      Some(HitShapeKind::Sphere) => &[
        [-1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, -2.0, 0.0],
        [0.0, 2.0, 0.0],
        [0.0, 0.0, -3.0],
        [0.0, 0.0, 3.0],
      ],
      Some(HitShapeKind::Cylinder) => &[
        [-1.0, -2.0, 0.0],
        [1.0, 2.0, 0.0],
        [0.0, 2.0, -3.0],
        [0.0, -2.0, 3.0],
        [0.0, 2.0, 0.0],
      ],
      Some(HitShapeKind::Box) | None => &[[-1.0, -2.0, -3.0], [1.0, 2.0, 3.0], [1.0, -2.0, 3.0]],
    };
    let positions: Index<Accessor> = builder.push_positions(points);
    let mesh: Index<Mesh> = builder.push(Mesh {
      extensions: None,
      extras: Default::default(),
      name: None,
      primitives: vec![Primitive {
        attributes: [(Checked::Valid(Semantic::Positions), positions)].into(),
        extensions: None,
        extras: Default::default(),
        indices: None,
        material: None,
        mode: Checked::Valid(Mode::Triangles),
        targets: None,
      }],
      weights: None,
    });

    builder.push(Node {
      mesh: Some(mesh),
      ..node
    })
  }

  /// Writes the model as a file whose arrays, when beside it, are in `<name>.bin`.
  ///
  /// # Errors
  ///
  /// Returns an error when the document does not write.
  pub fn write(self, format: GltfFormat, name: &str) -> XrfResult<GltfContent> {
    let mut builder: GltfBuilder = GltfBuilder::new("test");
    let root: Index<Node> = self.push_into(&mut builder);

    builder.into_content(root, format, name)
  }
}
