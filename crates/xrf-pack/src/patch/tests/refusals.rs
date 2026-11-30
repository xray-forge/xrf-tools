//! What a run refuses to do, and why each refusal is worth the run it stops.

use std::path::PathBuf;

use crate::patch::config::ArchivePatchConfig;
use crate::patch::tests::fixtures::{BASE_FILES, CONFIG_EDITED, config, create_tree, create_volumes_at, destination};
use crate::patch::{ArchivePatchOptions, ArchivePatcher};

/// The message a refused run produced.
fn refusal(configured: &ArchivePatchConfig, options: ArchivePatchOptions) -> String {
  ArchivePatcher::patch_opt(configured, options)
    .expect_err("the run is refused")
    .to_string()
}

#[test]
fn a_scope_matching_nothing_is_refused() {
  // The refusal that keeps a release gate from passing vacuously after a directory is renamed.
  let scope: &str = "patch_scope_matching_nothing_is_refused";
  let base: PathBuf = create_tree(scope, "base", BASE_FILES);
  let target: PathBuf = create_tree(scope, "target", BASE_FILES);
  let mut configured: ArchivePatchConfig = config(&base, &target, &destination(scope));

  configured.include = vec![String::from("renamed")];

  let message: String = refusal(&configured, ArchivePatchOptions::default());

  assert!(
    message.contains("matched no entry"),
    "'{message}' says the scope matched nothing"
  );
}

#[test]
fn a_destination_inside_a_compared_root_is_refused() {
  // `db/patches/` is both where a patch belongs and a directory someone would name as a base root.
  let scope: &str = "patch_destination_inside_a_root_is_refused";
  let base: PathBuf = create_tree(scope, "base", BASE_FILES);
  let target: PathBuf = create_tree(scope, "target", &[("configs\\system.ltx", CONFIG_EDITED)]);
  let inside: PathBuf = base.join("patches");
  let message: String = refusal(&config(&base, &target, &inside), ArchivePatchOptions::default());

  assert!(
    message.contains("is inside the base root"),
    "'{message}' names the root it would have been written into"
  );
}

#[test]
fn a_comparison_may_target_a_directory_a_publication_could_not() {
  // The destination guard protects a write. A comparison writes nothing, so it has nothing to protect.
  let scope: &str = "patch_comparison_ignores_the_destination_guard";
  let base: PathBuf = create_tree(scope, "base", BASE_FILES);
  let target: PathBuf = create_tree(scope, "target", &[("configs\\system.ltx", CONFIG_EDITED)]);

  ArchivePatcher::compare(&config(&base, &target, &base.join("patches"))).expect("a comparison has no destination");
}

#[test]
fn an_empty_root_set_is_refused_before_anything_is_mounted() {
  let scope: &str = "patch_empty_root_set_is_refused";
  let target: PathBuf = create_tree(scope, "target", BASE_FILES);
  let configured: ArchivePatchConfig = ArchivePatchConfig::new("", destination(scope), "patch").with_target(target);
  let message: String = refusal(&configured, ArchivePatchOptions::default());

  assert!(
    message.contains("no input was given"),
    "'{message}' names what is missing"
  );
}

#[test]
fn a_volume_registering_at_the_fs_root_is_refused() {
  // `$fs_root$\` unpacks at the root as a volume without metadata does, yet registers outside gamedata: judged by the
  // unpack root it passed, and its gamedata entries were compared as though they sat beside the target's.
  let scope: &str = "patch_fs_root_volume_is_refused";
  let base: PathBuf = create_volumes_at(
    scope,
    "base",
    Some("$fs_root$\\"),
    &[("gamedata\\configs\\system.ltx", CONFIG_EDITED)],
  );
  let target: PathBuf = create_tree(scope, "target", BASE_FILES);
  let message: String = refusal(
    &config(&base, &target, &destination(scope)),
    ArchivePatchOptions::default(),
  );

  assert!(
    message.contains("do not register at '$fs_root$\\gamedata\\'") && message.contains("registers at '$fs_root$\\'"),
    "'{message}' names the volume and where it registers"
  );
}

#[test]
fn a_root_holding_nothing_is_refused() {
  // An empty world would report every file of the other as a difference, which is not a comparison.
  let scope: &str = "patch_empty_root_is_refused";
  let base: PathBuf = create_tree(scope, "base", &[]);
  let target: PathBuf = create_tree(scope, "target", BASE_FILES);
  let message: String = refusal(
    &config(&base, &target, &destination(scope)),
    ArchivePatchOptions::default(),
  );

  assert!(
    message.contains("Nothing mounted") || message.contains("entry to compare"),
    "'{message}' says the side holds nothing"
  );
}
