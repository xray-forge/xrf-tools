use crate::GltfMaterialName;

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
