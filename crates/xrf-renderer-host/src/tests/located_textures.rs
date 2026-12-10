use xrf_renderer_contract::get_texture_name;

use crate::texture::located_textures::LocatedTextures;

const REFERENCE: &str = "prop\\prop_fence";
const PATH: &str = "textures\\prop\\prop_fence.dds";

/// A loader thread that looked before the file changed answers after the render thread forgot it.
#[test]
fn drops_an_answer_looked_for_before_its_name_was_forgotten() {
  let mut located: LocatedTextures = LocatedTextures::default();
  let epoch: u64 = located.get_epoch();

  located.forget(&[get_texture_name(REFERENCE)]);
  located.keep(REFERENCE, None, epoch);

  assert_eq!(located.get(REFERENCE), None, "the old miss is looked for again");

  located.keep(REFERENCE, Some(PATH.to_owned()), located.get_epoch());

  assert_eq!(located.get(REFERENCE), Some(Some(PATH)));
}

#[test]
fn forgets_only_the_names_it_is_given() {
  let mut located: LocatedTextures = LocatedTextures::default();

  located.keep(REFERENCE, Some(PATH.to_owned()), located.get_epoch());
  located.keep("prop\\prop_gate", None, located.get_epoch());
  located.forget(&[get_texture_name("prop\\prop_gate")]);

  assert_eq!(located.get(REFERENCE), Some(Some(PATH)));
  assert_eq!(located.get("prop\\prop_gate"), None);
}
