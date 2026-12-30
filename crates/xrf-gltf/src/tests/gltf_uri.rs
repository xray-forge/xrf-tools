use crate::format_uri;

#[test]
fn writes_separators_as_slashes_and_encodes_what_a_uri_cannot_hold() {
  assert_eq!(
    format_uri("..\\textures\\act\\act_face.dds"),
    "../textures/act/act_face.dds"
  );
  assert_eq!(format_uri("a b/100%/é.dds"), "a%20b/100%25/%C3%A9.dds");
}
