use crate::GltfMaterialName;

#[test]
fn a_material_is_called_as_written_or_without_the_number_of_a_copy() {
  assert!(GltfMaterialName::is_called("a\\b.001", "a\\b"));
  assert!(GltfMaterialName::is_called("a\\b.001", "a\\b.001"));
  assert!(!GltfMaterialName::is_called("a\\b", "a\\b.001"));
}

#[test]
fn takes_off_the_number_of_a_copy_and_nothing_else() {
  for (name, bare) in [
    ("wood\\planks\\models.model.001", "wood\\planks\\models.model"),
    ("wood\\planks\\models.model", "wood\\planks\\models.model"),
    ("wood\\planks\\models.model.0001", "wood\\planks\\models.model.0001"),
    ("wood", "wood"),
  ] {
    assert_eq!(GltfMaterialName::strip_copy_number(name), bare);
  }
}
