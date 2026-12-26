use serde::{Deserialize, Serialize};

/// Method of generating vertex tangents and binormals, the basis of normal maps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TangentMethod {
  /// The Actor Editor's export, NVIDIA's MeshMender (2003).
  ///
  /// Vanilla's OGFs carry this basis. Vanilla's bump maps are generated from height maps rather than baked, so they
  /// shade alike under either method.
  #[default]
  ActorEditor,
  /// MikkTSpace, the basis of Blender, `blender-xray`'s OGF export, glTF and the common bakers.
  ///
  /// A normal map baked against it shades as baked.
  MikkTSpace,
}
