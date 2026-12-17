#![expect(clippy::print_stdout, reason = "a build script speaks to Cargo through stdout")]

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use jiff::{Timestamp, Unit};

/// The build-script half: records what a binary should be able to say about itself, for
/// [`build_info!`](macro@crate::build_info) to read back.
pub struct BuildInfoEmitter;

impl BuildInfoEmitter {
  /// What every binary of the workspace is built from beside its own package, relative to the workspace's root.
  const WORKSPACE_SOURCES: [&str; 5] = [".cargo", "Cargo.lock", "Cargo.toml", "crates", "rust-toolchain.toml"];

  /// Write the build description into the compiling crate's environment, taken again whenever a source of the binary
  /// changes: the workspace's own, and its package's `sources`, files or directories relative to the package. They
  /// alone make it dirty, so the mark never outlives the build it was taken for.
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

    // Any `rerun-if` directive replaces cargo's default of re-running whenever a package file changes, so
    // every input has to be named. Without the Git log a local commit would leave a stale hash embedded.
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

    // The names written here are the ones `build_info!` reads, which `option_env!` needs spelled as literals there.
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
    // Supplied by CI so the recorded instant is the workflow's, and computed otherwise: two dirty builds
    // of one commit are otherwise indistinguishable, which is exactly the local case.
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

  /// What an input is set to, an empty one being unset: rustc inherits it, and `option_env!` would read it back as a
  /// field present and blank where nothing here wrote over it.
  fn read_variable(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
  }

  /// Set a variable only when there is a value, so the reader sees absence rather than an empty string.
  fn emit_variable(name: &str, value: Option<String>) {
    if let Some(value) = value.filter(|value| !value.is_empty()) {
      println!("cargo::rustc-env={name}={value}");
    }
  }

  /// How hard the compiler was asked to work: the level cargo resolved, and the `CARGO_PROFILE_RELEASE_*` overrides
  /// for link-time optimisation and codegen units, since a build script is told nothing else of the profile.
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

  /// Whether `sources` carry changes or untracked files that are in no commit, or Git cannot tell. The index is only
  /// read, as another Git command may hold it while this builds.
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

  /// A command's trimmed standard output, treating any failure to run or succeed as an absent answer.
  fn command_output(command: &mut Command) -> Option<String> {
    let output: Output = command.output().ok()?;

    output
      .status
      .success()
      .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
  }

  /// The current instant, to a whole second.
  fn built_at() -> String {
    let now: Timestamp = Timestamp::now();

    now.round(Unit::Second).unwrap_or(now).to_string()
  }
}
