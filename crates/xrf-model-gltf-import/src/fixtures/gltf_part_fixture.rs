use xrf_error::XrfResult;
use xrf_gltf::json::material::PbrMetallicRoughness;
use xrf_gltf::json::mesh::{Mode, Primitive, Semantic};
use xrf_gltf::json::texture::Info;
use xrf_gltf::json::validation::Checked;
use xrf_gltf::json::{Accessor, Index, Material, Mesh, Node};
use xrf_gltf::{GltfBuilder, GltfContent, GltfFormat};

use crate::fixtures::GltfImageFixture;

/// Model of one triangle in glTF's space, which faces +Z as its front does.
pub struct GltfPartFixture {
  pub node: Node,
  pub material: &'static str,
  /// Picture of the material's base colour, or `None` for a material without one.
  pub image: Option<GltfImageFixture>,
  /// Set of texture coordinates that the picture lies on. One past the first is the only one with [`Self::UVS`].
  pub uv_set: u32,
  pub mode: Mode,
  pub positions: [[f32; 3]; 3],
  pub indices: [u16; 3],
  /// Normal of every vertex, or `None` for a part without normals.
  pub normal: Option<[f32; 3]>,
  /// Bones of each vertex by their place in a skin, or `None` for a part that none moves.
  pub joints: Option<[[u16; 4]; 3]>,
  pub weights: [[f32; 4]; 3],
}

impl Default for GltfPartFixture {
  fn default() -> Self {
    Self {
      node: Node {
        name: Some(String::from("part")),
        ..Node::default()
      },
      material: "wood\\wood_planks\\models.model",
      image: None,
      uv_set: 0,
      mode: Mode::Triangles,
      positions: [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
      indices: [0, 1, 2],
      normal: Some([0.0, 0.0, 1.0]),
      joints: None,
      weights: [[1.0, 0.0, 0.0, 0.0]; 3],
    }
  }
}

impl GltfPartFixture {
  pub const UVS: [[f32; 2]; 3] = [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0]];

  /// Adds the part to a document and returns its node.
  pub fn push_into(self, builder: &mut GltfBuilder) -> Index<Node> {
    let mut attributes: Vec<(Checked<Semantic>, Index<Accessor>)> = vec![
      (
        Checked::Valid(Semantic::Positions),
        builder.push_positions(&self.positions),
      ),
      (
        Checked::Valid(Semantic::TexCoords(self.uv_set)),
        builder.push_texture_coordinates(&Self::UVS),
      ),
    ];

    for set in 0..self.uv_set {
      attributes.push((
        Checked::Valid(Semantic::TexCoords(set)),
        builder.push_texture_coordinates(&[[0.5; 2]; 3]),
      ));
    }

    if let Some(normal) = self.normal {
      attributes.push((Checked::Valid(Semantic::Normals), builder.push_normals(&[normal; 3])));
    }

    if let Some(joints) = self.joints {
      attributes.push((Checked::Valid(Semantic::Joints(0)), builder.push_joints(&joints)));
      attributes.push((
        Checked::Valid(Semantic::Weights(0)),
        builder.push_weights(&self.weights),
      ));
    }

    let indices: Index<Accessor> = builder.push_indices(&self.indices);
    let base_color_texture: Option<Info> = self.image.map(|it| Info {
      index: it.push_into(builder),
      tex_coord: self.uv_set,
      extensions: None,
      extras: Default::default(),
    });
    let material: Index<Material> = builder.push(Material {
      name: Some(self.material.to_owned()),
      pbr_metallic_roughness: PbrMetallicRoughness {
        base_color_texture,
        ..PbrMetallicRoughness::default()
      },
      ..Material::default()
    });
    let mesh: Index<Mesh> = builder.push(Mesh {
      extensions: None,
      extras: Default::default(),
      name: None,
      primitives: vec![Primitive {
        attributes: attributes.into_iter().collect(),
        extensions: None,
        extras: Default::default(),
        indices: Some(indices),
        material: Some(material),
        mode: Checked::Valid(self.mode),
        targets: None,
      }],
      weights: None,
    });

    builder.push(Node {
      mesh: Some(mesh),
      ..self.node
    })
  }

  /// Writes the part as a file whose arrays, when beside it, are in `<name>.bin`.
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
