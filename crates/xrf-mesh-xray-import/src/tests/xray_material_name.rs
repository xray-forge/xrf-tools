use crate::xray_material_name::XrayMaterialName;

#[test]
fn reads_back_every_name_it_writes() {
  for (texture, shader) in [
    ("act\\act_coat", "models\\model"),
    ("act\\act_coat", "default"),
    ("ui\\ui_logo", ""),
    ("", "models\\model"),
    ("plain", "effects\\water\\still"),
  ] {
    let name: XrayMaterialName = XrayMaterialName {
      texture: texture.into(),
      shader: shader.into(),
    };

    assert_eq!(XrayMaterialName::from(name.to_string().as_str()), name);
  }
}

#[test]
fn takes_a_name_without_a_backslash_for_a_texture() {
  let name: XrayMaterialName = XrayMaterialName::from("concrete");

  assert_eq!(name.texture, "concrete");
  assert_eq!(name.shader, "");
}
