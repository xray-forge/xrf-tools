/// Generates NGX's bindings, links it and sets the `xrf_dlss_sdk` cfg on the targets NVIDIA ships the SDK for. Other
/// targets build without DLSS.
fn main() {
  println!("cargo::rustc-check-cfg=cfg(xrf_dlss_sdk)");
  println!("cargo::rerun-if-env-changed=DLSS_SDK");
  println!("cargo::rerun-if-env-changed=VULKAN_SDK");
  println!("cargo::rerun-if-env-changed=LIBCLANG_PATH");
  println!("cargo::rerun-if-changed=src/ngx/wrapper.h");

  #[cfg(feature = "sdk")]
  sdk::bind();
}

#[cfg(feature = "sdk")]
mod sdk {
  use std::env;
  use std::path::PathBuf;

  /// Directory of the SDK's static libraries for a target.
  ///
  /// The runtime library is not named here: a binary loads it from its own `bin/`, not from the SDK used to build it.
  struct Platform {
    libraries: &'static str,
  }

  /// Returns whether bindgen uses the libclang that `cargo make fetch-sdks` put in `.sdks/libclang` on a Windows host.
  ///
  /// `.cargo/config.toml` points `LIBCLANG_PATH` there. On other hosts that directory links to the system's libclang.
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
      },
      ("linux", "x86_64") => Platform {
        libraries: "lib/Linux_x86_64",
      },
      // NVIDIA ships no libraries for other targets, including macOS.
      _ => return,
    };

    println!("cargo::rustc-cfg=xrf_dlss_sdk");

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
      "cargo::rustc-link-search=native={}",
      sdk.join(platform.libraries).display()
    );

    match os.as_str() {
      // The library must match the target's C runtime. It reads NGX's paths from the registry, so advapi32 is linked
      // for binaries that use nothing else of it, such as the crate's tests.
      "windows" => {
        println!(
          "cargo::rustc-link-lib=static={}",
          if is_crt_static { "nvsdk_ngx_s" } else { "nvsdk_ngx_d" }
        );
        println!("cargo::rustc-link-lib=dylib=advapi32");
      }
      _ => {
        println!("cargo::rustc-link-lib=static=nvsdk_ngx");
        println!("cargo::rustc-link-lib=dylib=stdc++");
        println!("cargo::rustc-link-lib=dylib=dl");
      }
    }

    let is_libclang_fetched: bool = is_libclang_fetched();

    // Vulkan's types come from ash, so only NGX's are generated; its static inline helpers are compiled into their own
    // library. The fetched libclang must not search a system clang's headers: another version's intrinsic headers (LLVM
    // 20 on the CI runners) do not parse with libclang 18.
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
