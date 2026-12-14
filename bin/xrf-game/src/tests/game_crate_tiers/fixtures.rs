use std::path::Path;

pub(crate) fn game_root() -> &'static Path {
  Path::new(env!("CARGO_MANIFEST_DIR"))
}
