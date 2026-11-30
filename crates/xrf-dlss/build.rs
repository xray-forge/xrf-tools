/// Built with the SDK for a target NVIDIA ships it for, binds NGX's C API, compiles its inline helpers, links its
/// library, records where its runtime library lies, which a build that ships none loads, and sets `xrf_dlss_sdk`, which
/// the crate's code is gated on: a target with no SDK builds as one without the feature does.
fn main() {
  println!("cargo:rustc-check-cfg=cfg(xrf_dlss_sdk)");
  println!("cargo:rerun-if-env-changed=DLSS_SDK");
  println!("cargo:rerun-if-env-changed=VULKAN_SDK");
  println!("cargo:rerun-if-env-changed=LIBCLANG_PATH");
  println!("cargo:rerun-if-changed=src/ngx/wrapper.h");

  #[cfg(feature = "sdk")]
  sdk::bind();
}

#[cfg(feature = "sdk")]
mod sdk {
  use std::env;
  use std::path::PathBuf;

  /// The SDK's directories for a target: its static libraries and its runtime library.
  struct Platform {
    libraries: &'static str,
    runtime: &'static str,
  }

  /// Whether bindgen loads the libclang `cargo make fetch-sdks` placed in `.sdks/libclang` on a Windows host, where
  /// `.cargo/config.toml` points `LIBCLANG_PATH`; elsewhere that directory links the system's libclang.
  fn is_libclang_fetched() -> bool {
    let fetched: Option<PathBuf> = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("../../.sdks/libclang")
      .canonicalize()
      .ok();
    let used: Option<PathBuf> = env::var_os("LIBCLANG_PATH").and_then(|path| PathBuf::from(path).canonicalize().ok());

    cfg!(windows) && fetched.is_some() && used == fetched
  }

  pub(crate) fn bind() {
    let os: String = env::var("CARGO_CFG_TARGET_OS").expect("Cargo sets the target OS");
    let arch: String = env::var("CARGO_CFG_TARGET_ARCH").expect("Cargo sets the target architecture");
    let platform: Platform = match (os.as_str(), arch.as_str()) {
      ("windows", "x86_64") => Platform {
        libraries: "lib/Windows_x86_64/x64",
        runtime: "lib/Windows_x86_64/rel",
      },
      ("linux", "x86_64") => Platform {
        libraries: "lib/Linux_x86_64",
        runtime: "lib/Linux_x86_64/rel",
      },
      // NVIDIA ships no libraries for the target, macOS among them.
      _ => return,
    };

    println!("cargo:rustc-cfg=xrf_dlss_sdk");

    let sdk: PathBuf = PathBuf::from(env::var("DLSS_SDK").expect("DLSS_SDK is set; run `cargo make fetch-sdks`"));
    let vulkan: PathBuf =
      PathBuf::from(env::var("VULKAN_SDK").expect("VULKAN_SDK is set; run `cargo make fetch-sdks`"));
    let out: PathBuf = PathBuf::from(env::var("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let is_crt_static: bool =
      env::var("CARGO_CFG_TARGET_FEATURE").is_ok_and(|it| it.split(',').any(|f| f == "crt-static"));
    let includes: [PathBuf; 2] = [sdk.join("include"), vulkan.join("include")];
    let wrapper: PathBuf = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("Cargo sets the manifest's directory"))
      .join("src/ngx/wrapper.h");

    println!(
      "cargo:rustc-link-search=native={}",
      sdk.join(platform.libraries).display()
    );
    println!(
      "cargo:rustc-env=XRF_DLSS_RUNTIME={}",
      sdk.join(platform.runtime).display()
    );

    match os.as_str() {
      // The library built against the target's C runtime. It reads NGX's paths from the registry, which a binary
      // linking nothing else of advapi32 (the crate's own tests) would leave unresolved.
      "windows" => {
        println!(
          "cargo:rustc-link-lib=static={}",
          if is_crt_static { "nvsdk_ngx_s" } else { "nvsdk_ngx_d" }
        );
        println!("cargo:rustc-link-lib=dylib=advapi32");
      }
      _ => {
        println!("cargo:rustc-link-lib=static=nvsdk_ngx");
        println!("cargo:rustc-link-lib=dylib=stdc++");
        println!("cargo:rustc-link-lib=dylib=dl");
      }
    }

    let is_libclang_fetched: bool = is_libclang_fetched();

    // Vulkan's own types come from ash, so only NGX's are generated; its static inline helpers are compiled into a
    // library of their own. The fetched libclang takes no system clang's headers: a clang on PATH of another version
    // (LLVM 20 on the CI runners) has intrinsic headers that libclang 18 cannot parse.
    bindgen::Builder::default()
      .header(wrapper.to_string_lossy())
      .detect_include_paths(!is_libclang_fetched)
      .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
      .wrap_static_fns(true)
      .wrap_static_fns_path(out.join("wrap_static_fns"))
      .clang_args(includes.iter().map(|include| format!("-I{}", include.display())))
      .allowlist_item(".*NGX.*")
      .blocklist_item("Vk.*")
      .blocklist_item("PFN_vk.*")
      .blocklist_item(".*Cuda.*")
      .blocklist_item(".*CUDA.*")
      .generate()
      .expect("NGX's headers bind")
      .write_to_file(out.join("bindings.rs"))
      .expect("NGX's bindings are written");

    cc::Build::new()
      .file(out.join("wrap_static_fns.c"))
      .includes(&includes)
      .compile("wrap_static_fns");
  }
}
