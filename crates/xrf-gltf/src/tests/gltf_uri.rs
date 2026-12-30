use crate::{format_uri, parse_uri};

#[test]
fn writes_separators_as_slashes_and_encodes_what_a_uri_cannot_hold() {
  assert_eq!(
    format_uri("..\\textures\\act\\act_face.dds"),
    "../textures/act/act_face.dds"
  );
  assert_eq!(format_uri("a b/100%/é.dds"), "a%20b/100%25/%C3%A9.dds");
}

#[test]
fn reads_back_the_paths_it_writes_and_nothing_that_is_no_path() {
  for path in ["../textures/act/act_face.dds", "a b/100%/é.dds"] {
    assert_eq!(parse_uri(&format_uri(path)).as_deref(), Some(path));
  }

  for uri in [
    "",
    "/a.png",
    "%2Fa.png",
    "%5C%5Chost/a.png",
    "C%3A/a.png",
    "data:image/png;base64,AAAA",
    "https://a/b.png",
    "a%2",
    "a%zz",
    "%ff",
  ] {
    assert_eq!(parse_uri(uri), None, "{uri}");
  }
}
