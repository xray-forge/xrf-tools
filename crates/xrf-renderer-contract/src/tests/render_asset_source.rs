use crate::host::render_asset_source::{get_texture_name, strip_texture_extension};

#[test]
fn strips_an_image_extension_alone() {
  for (reference, stem) in [
    ("fire\\fire_anim.tga", "fire\\fire_anim"),
    ("fire\\fire_anim.DDS", "fire\\fire_anim"),
    ("fire\\fire_anim", "fire\\fire_anim"),
    ("wall\\wall.v2", "wall\\wall.v2"),
    ("wall\\wall.v2.tga", "wall\\wall.v2"),
    ("wall\\wall_bump#", "wall\\wall_bump#"),
    ("wall\\wall.thm", "wall\\wall.thm"),
    ("wall.dds\\wall", "wall.dds\\wall"),
  ] {
    assert_eq!(strip_texture_extension(reference), stem);
  }
}

#[test]
fn names_a_texture_alike_by_any_spelling() {
  assert_eq!(get_texture_name("Fire\\Fire_Anim.TGA"), "fire_anim");
  assert_eq!(get_texture_name("fire/fire_anim"), "fire_anim");
}
