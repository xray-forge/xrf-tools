#![expect(clippy::print_stdout, reason = "a build script speaks to Cargo through stdout")]

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use jiff::{Timestamp, Unit};

/// Records a binary's metadata from its build script, for [`build_info!`](macro@crate::build_info) to read back.
pub struct BuildInfoEmitter;

impl BuildInfoEmitter {
  /// Sources that every binary of the workspace is built from beside its own package, relative to the workspace's root.
  const WORKSPACE_SOURCES: [&str; 5] = [".cargo", "Cargo.lock", "Cargo.toml", "crates", "rust-toolchain.toml"];

  /// Writes the build metadata into the environment of the crate being compiled.
  ///
  /// `sources` are the package's own files or directories, relative to the package. A change in them or in the
  /// workspace's sources reruns the build script, and only they make the build dirty.
  pub fn emit<P: AsRef<Path>>(sources: &[P]) {
    let workspace: &Path = Path::new(env!("CARGO_MANIFEST_DIR"))
      .ancestors()
      .nth(2)
      .expect("the crate lies in the workspace's crates directory");
    let sources: Vec<PathBuf> = sources
      .iter()
      .map(|source| source.as_ref().to_path_buf())
      .chain(Self::WORKSPACE_SOURCES.iter().map(|source| workspace.join(source)))
      .collect();

    // A `rerun-if` directive replaces Cargo's default of rerunning on any package change, so every input is named. The
    // Git log is one, or a local commit would leave a stale hash.
    for source in &sources {
      println!("cargo::rerun-if-changed={}", source.display());
    }

    for variable in [
      "XRF_BUILD_KIND",
      "XRF_BUILD_TIMESTAMP",
      "GITHUB_SHA",
      "GITHUB_REF_NAME",
      "GITHUB_RUN_ID",
      "CARGO_PROFILE_RELEASE_LTO",
      "CARGO_PROFILE_RELEASE_CODEGEN_UNITS",
    ] {
      println!("cargo::rerun-if-env-changed={variable}");
    }

    if let Some(git_dir) = Self::git_output(&["rev-parse", "--absolute-git-dir"]) {
      println!("cargo::rerun-if-changed={git_dir}/HEAD");
      println!("cargo::rerun-if-changed={git_dir}/logs/HEAD");
    }

    // `build_info!` repeats these names, since `option_env!` needs literals.
    Self::emit_variable("XRF_BUILD_KIND", Self::read_variable("XRF_BUILD_KIND"));
    Self::emit_variable(
      "XRF_BUILD_COMMIT",
      Self::read_variable("GITHUB_SHA").or_else(|| Self::git_output(&["rev-parse", "HEAD"])),
    );
    Self::emit_variable(
      "XRF_BUILD_REF",
      Self::read_variable("GITHUB_REF_NAME").or_else(|| Self::git_output(&["rev-parse", "--abbrev-ref", "HEAD"])),
    );
    Self::emit_variable("XRF_BUILD_DIRTY", Some(Self::is_dirty(&sources).to_string()));
    // CI supplies the workflow's time. A local build records its own, which tells two dirty builds of one commit apart.
    Self::emit_variable(
      "XRF_BUILD_TIMESTAMP",
      Self::read_variable("XRF_BUILD_TIMESTAMP").or_else(|| Some(Self::built_at())),
    );
    Self::emit_variable("XRF_BUILD_TARGET", Self::read_variable("TARGET"));
    Self::emit_variable("XRF_BUILD_RUSTC", Self::rustc_version());
    Self::emit_variable("XRF_BUILD_PROFILE", Self::read_variable("PROFILE"));
    Self::emit_variable("XRF_BUILD_OPTIMIZATION", Some(Self::optimization()));
    Self::emit_variable("XRF_BUILD_RUN_ID", Self::read_variable("GITHUB_RUN_ID"));
  }

  /// Returns the value of an input, treating an empty one as unset. Otherwise `option_env!` would read the inherited
  /// variable as a present but blank field.
  fn read_variable(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
  }

  /// Sets a variable only when it has a value, so the reader sees it as absent rather than empty.
  fn emit_variable(name: &str, value: Option<String>) {
    if let Some(value) = value.filter(|value| !value.is_empty()) {
      println!("cargo::rustc-env={name}={value}");
    }
  }

  /// Returns the optimization summary: Cargo's level, and the `CARGO_PROFILE_RELEASE_*` overrides of link-time
  /// optimization and codegen units, since Cargo tells a build script nothing else of the profile.
  fn optimization() -> String {
    let level: String = Self::read_variable("OPT_LEVEL").unwrap_or_else(|| String::from("unknown"));
    let lto: String =
      Self::read_variable("CARGO_PROFILE_RELEASE_LTO").unwrap_or_else(|| String::from("profile default"));
    let units: String =
      Self::read_variable("CARGO_PROFILE_RELEASE_CODEGEN_UNITS").unwrap_or_else(|| String::from("profile default"));

    format!("opt-level={level}, lto={lto}, codegen-units={units}")
  }

  fn rustc_version() -> Option<String> {
    let rustc: String = Self::read_variable("RUSTC").unwrap_or_else(|| String::from("rustc"));

    Self::command_output(Command::new(rustc).arg("--version"))
  }

  /// Returns whether `sources` have uncommitted changes or untracked files, or Git cannot tell. It takes no optional
  /// locks, since another Git command may hold the index during the build.
  fn is_dirty(sources: &[PathBuf]) -> bool {
    Self::command_output(
      Command::new("git")
        .args([
          "--no-optional-locks",
          "status",
          "--porcelain",
          "--untracked-files=normal",
          "--",
        ])
        .args(sources),
    )
    .is_none_or(|status| !status.is_empty())
  }

  fn git_output(arguments: &[&str]) -> Option<String> {
    Self::command_output(Command::new("git").args(arguments))
  }

  /// Returns a command's trimmed standard output, or `None` when it fails.
  fn command_output(command: &mut Command) -> Option<String> {
    let output: Output = command.output().ok()?;

    output
      .status
      .success()
      .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
  }

  /// Returns the current time, rounded to a whole second.
  fn built_at() -> String {
    let now: Timestamp = Timestamp::now();

    now.round(Unit::Second).unwrap_or(now).to_string()
  }
}
