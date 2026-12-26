fn main() {
  // Gives the executable the application icon. `compile` does nothing for a target other than Windows.
  println!("cargo::rerun-if-changed=xrf-game-mcp.rc");
  println!("cargo::rerun-if-changed=icons");

  embed_resource::compile("xrf-game-mcp.rc", embed_resource::NONE)
    .manifest_required()
    .expect("failed to embed the windows resource");
}
