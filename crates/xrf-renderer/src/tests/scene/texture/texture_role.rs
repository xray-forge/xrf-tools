use xrf_material::MaterialBlend;

use crate::scene::texture::texture_role::TextureRole;

#[test]
fn texture_roles_are_listed_in_declaration_order() {
  for (index, role) in TextureRole::ALL.iter().enumerate() {
    assert_eq!(*role as usize, index);
  }

  assert_eq!(TextureRole::ALL.len(), TextureRole::Distortion as usize + 1);
}

// A rebuilt diffuse has the same placeholders as a shipped one.
#[test]
fn rebuilt_diffuses_are_diffuses() {
  for role in [TextureRole::Base, TextureRole::CutOutBase, TextureRole::BlendedBase] {
    assert!(role.is_diffuse());
    assert_eq!(role.get_neutral(), TextureRole::Base.get_neutral());
  }

  assert!(!TextureRole::Detail.is_diffuse());
}

// A diffuse is rebuilt only where its alpha cuts or weights its colour: an added or multiplied sprite shows the colour
// under its clear texels, and an opaque surface's alpha is no coverage.
#[test]
fn rebuilds_the_diffuse_of_what_its_alpha_cuts_or_weighs() {
  let added = |is_weighted: bool| MaterialBlend::Additive {
    cutoff: 0.0,
    is_weighted,
  };

  assert_eq!(
    TextureRole::get_diffuse(MaterialBlend::Masked { cutoff: 0.8 }),
    TextureRole::CutOutBase
  );
  assert_eq!(
    TextureRole::get_diffuse(MaterialBlend::Alpha { cutoff: 0.0 }),
    TextureRole::BlendedBase
  );
  assert_eq!(TextureRole::get_diffuse(added(true)), TextureRole::BlendedBase);
  assert_eq!(TextureRole::get_diffuse(added(false)), TextureRole::Base);
  assert_eq!(
    TextureRole::get_diffuse(MaterialBlend::Multiply { is_doubled: false }),
    TextureRole::Base
  );
  assert_eq!(TextureRole::get_diffuse(MaterialBlend::Opaque), TextureRole::Base);
}
