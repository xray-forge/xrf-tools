use crate::scene::texture::texture_role::TextureRole;

#[test]
fn texture_roles_are_listed_in_declaration_order() {
  for (index, role) in TextureRole::ALL.iter().enumerate() {
    assert_eq!(*role as usize, index);
  }

  assert_eq!(TextureRole::ALL.len(), TextureRole::Distortion as usize + 1);
}

// A diffuse rebuilt as a cut-out is stood in for and drawn while it loads as the shipped one is.
#[test]
fn rebuilt_cut_out_is_a_diffuse() {
  assert!(TextureRole::Base.is_diffuse());
  assert!(TextureRole::CutOutBase.is_diffuse());
  assert!(!TextureRole::Detail.is_diffuse());
  assert_eq!(TextureRole::CutOutBase.get_neutral(), TextureRole::Base.get_neutral());
}
