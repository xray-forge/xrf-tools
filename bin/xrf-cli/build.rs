use xrf_build_info::BuildInfoEmitter;

fn main() {
  BuildInfoEmitter::emit(&["."]);

  // Gives the executable the application's icon in Explorer, shortcuts and the console window. `compile` returns
  // `NotWindows` and does nothing for another target, so no cfg is needed.
  embed_resource::compile("xrf-cli.rc", embed_resource::NONE)
    .manifest_required()
    .expect("failed to embed the windows resource");
}
