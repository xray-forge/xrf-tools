use std::env;

fn main() {
  // Every plugin crate builds with this script (`build = "../xrf-app-core/build.rs"`), so it names itself by that path,
  // which from this crate's own directory is the same file.
  println!("cargo::rerun-if-changed=../xrf-app-core/build.rs");

  // Tauri's Windows runtime imports from version 6 of the common controls, which only a manifest asking for it loads:
  // the application gets one from tauri-build, and this crate's test binary, the one thing it links, would fail to start.
  if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
    println!("cargo::rustc-link-arg=/MANIFEST:EMBED");
    println!(
      "cargo::rustc-link-arg=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' \
       version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
    );
  }
}
