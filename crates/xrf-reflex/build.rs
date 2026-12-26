/// Compiles the layout probe of NVAPI's headers and sets the `xrf_reflex_sdk` cfg, which enables the tests that compare
/// the bindings with them.
///
/// Only for Windows targets with the `sdk` feature: NVAPI exists only on Windows.
fn main() {
  println!("cargo::rustc-check-cfg=cfg(xrf_reflex_sdk)");
  println!("cargo::rerun-if-env-changed=NVAPI_SDK");
  println!("cargo::rerun-if-changed=src/nvapi/nvapi_layout.c");

  #[cfg(feature = "sdk")]
  sdk::probe();
}

#[cfg(feature = "sdk")]
mod sdk {
  use std::env;
  use std::path::PathBuf;

  pub(crate) fn probe() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
      return;
    }

    let sdk: PathBuf = PathBuf::from(env::var("NVAPI_SDK").expect("NVAPI_SDK is set; run `cargo make fetch-sdks`"));

    println!("cargo::rustc-cfg=xrf_reflex_sdk");

    cc::Build::new()
      .file("src/nvapi/nvapi_layout.c")
      .include(&sdk)
      .compile("xrf_nvapi_layout");
  }
}
