use xrf_material::XraySurfaceDraw;

use crate::scene::texture::texture_role::TextureRole;

#[test]
fn texture_roles_are_listed_in_declaration_order() {
  for (index, role) in TextureRole::ALL.iter().enumerate() {
    assert_eq!(*role as usize, index);
  }

  assert_eq!(TextureRole::ALL.len(), TextureRole::Distortion as usize + 1);
}

// A rebuilt diffuse is stood in for and drawn while it loads as the shipped one is.
#[test]
fn rebuilt_diffuses_are_diffuses() {
  for role in [TextureRole::Base, TextureRole::CutOutBase, TextureRole::BlendedBase] {
    assert!(role.is_diffuse());
    assert_eq!(role.get_neutral(), TextureRole::Base.get_neutral());
  }

  assert!(!TextureRole::Detail.is_diffuse());
}

// Only where its alpha cuts or weighs its colour is a diffuse rebuilt: an added or multiplied sprite shows the colour
// under its clear texels, and an opaque surface's alpha is no coverage.
#[test]
fn rebuilds_the_diffuse_of_what_its_alpha_cuts_or_weighs() {
  let added = |is_weighted: bool| XraySurfaceDraw::Added {
    reference: 0,
    is_weighted,
  };

  assert_eq!(
    TextureRole::get_diffuse(XraySurfaceDraw::AlphaTested { reference: 200 }),
    TextureRole::CutOutBase
  );
  assert_eq!(
    TextureRole::get_diffuse(XraySurfaceDraw::Blended { reference: 0 }),
    TextureRole::BlendedBase
  );
  assert_eq!(TextureRole::get_diffuse(added(true)), TextureRole::BlendedBase);
  assert_eq!(TextureRole::get_diffuse(added(false)), TextureRole::Base);
  assert_eq!(
    TextureRole::get_diffuse(XraySurfaceDraw::Multiplied { is_doubled: false }),
    TextureRole::Base
  );
  assert_eq!(TextureRole::get_diffuse(XraySurfaceDraw::Opaque), TextureRole::Base);
}
