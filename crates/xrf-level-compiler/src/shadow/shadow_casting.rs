use serde::{Deserialize, Serialize};

/// Effect of a ray model face on a light ray, as in the SDK's lighters (`getLastRP_Scale`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShadowCasting {
  /// The ray passes, because the compiler shader casts no shadow.
  None,
  /// The texture's alpha dims the ray, letting `1 - alpha` or `1 - alpha²` through depending on the ray rules.
  AlphaTested,
  /// The ray is blocked.
  Opaque,
}
