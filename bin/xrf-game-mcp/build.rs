fn main() {
  // Gives the executable the application mark in Explorer, shortcuts and the console window. `compile` reports
  // `NotWindows` and does nothing when the target is not Windows, so it needs no cfg of its own.
  println!("cargo::rerun-if-changed=xrf-game-mcp.rc");
  println!("cargo::rerun-if-changed=icons");

  embed_resource::compile("xrf-game-mcp.rc", embed_resource::NONE)
    .manifest_required()
    .expect("failed to embed the windows resource");
}
