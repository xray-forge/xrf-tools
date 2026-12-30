/// Names of materials as editors write them into glTF files.
pub struct GltfMaterialName;

impl GltfMaterialName {
  /// Returns the name without the number that Blender adds to a second one, `.001`.
  pub fn strip_copy_number(name: &str) -> &str {
    name
      .rsplit_once('.')
      .filter(|(_, number)| number.len() == 3 && number.bytes().all(|it| it.is_ascii_digit()))
      .map_or(name, |(name, _)| name)
  }
}
