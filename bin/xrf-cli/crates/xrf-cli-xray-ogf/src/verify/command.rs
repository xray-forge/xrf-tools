use std::path::PathBuf;

use clap::{ArgMatches, Command};
use xrf_cli_core::arguments::{FurtherRootsArgument, InputArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_collections::BTreeMap;
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use crate::verify::ogf_verification_result::OgfVerificationResult;
use crate::verify::ogf_verification_stats::OgfVerificationStats;
use crate::verify::ogf_verifier::OgfVerifier;
use crate::verify::report::OgfVerifyReport;

#[derive(Default)]
pub(crate) struct VerifyCommand;

impl GenericCommand for VerifyCommand {
  fn operation(&self) -> &'static str {
    "verify"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to an OGF file, or to a directory of them")
  }

  fn declare(&self, command: Command) -> Command {
    FurtherRootsArgument::declare(
      command.about("Verify that OGF visuals can be packed for rendering"),
      "textures",
    )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);
    let roots: Vec<PathBuf> = FurtherRootsArgument::of(matches);

    let output: OutputOptions = context.get_output().clone();

    xrf_output::info!(output, "Verifying ogf visuals in {}", format_path(path));

    for root in &roots {
      xrf_output::info!(output, "Searching textures in {} as well", format_path(root));
    }

    // Opened before the sweep, so a bad root fails once instead of turning every reference into a miss.
    FurtherRootsArgument::open_search(None, &roots)?;

    let result: OgfVerificationResult = OgfVerifier::new(path, roots).run();

    Self::print_stats(&output, &result);
    ReportVerdict::print_findings(&output, &result.report);

    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| OgfVerifyReport::new(&result.stats, &result.report))?;

    ReportVerdict::conclude(&output, &result.report, "Verification of ogf visuals")
  }
}

impl VerifyCommand {
  fn print_stats(output: &OutputOptions, result: &OgfVerificationResult) {
    let stats: &OgfVerificationStats = &result.stats;

    xrf_output::info!(
      output,
      "Swept {} visuals in {}",
      stats.files,
      xrf_units::format_duration(result.duration)
    );
    xrf_output::info!(
      output,
      "Submeshes: {} total, {} packed, {} unsupported, {} malformed",
      stats.submeshes,
      stats.packed_submeshes,
      stats.unsupported_submeshes,
      stats.malformed_submeshes
    );
    xrf_output::info!(
      output,
      "Progressive submeshes: {}, of which {} draw only part of their index buffer",
      stats.progressive_submeshes,
      stats.progressive_submeshes_drawing_part_of_the_buffer
    );
    xrf_output::info!(
      output,
      "Skinned submeshes: {}, vertices whose weights do not sum to one: {}",
      stats.skinned_submeshes,
      stats.vertices_with_stray_skin_weights
    );
    xrf_output::info!(
      output,
      "Unreadable files: {}, files with nothing drawable: {}, bounds disagreements: {}",
      stats.unreadable_files,
      stats.files_without_geometry,
      stats.bounds_disagreements
    );

    xrf_output::info!(
      output,
      "Texture references: {} total, {} resolved, {} missing, {} unreadable, {} visuals with no root",
      stats.texture_references,
      stats.resolved_texture_references,
      stats.missing_texture_references,
      stats.unreadable_textures,
      stats.visuals_without_root
    );
    xrf_output::info!(
      output,
      "Distinct textures: {}, of which {} carry no mip chain; {} references resolved inside archives and were not read",
      stats.distinct_textures,
      stats.textures_without_mipmaps,
      stats.located_texture_references
    );

    Self::print_distribution(output, "Header versions", &stats.versions);
    Self::print_distribution(output, "Root model types", &stats.root_model_types);
    Self::print_distribution(output, "Submesh model types", &stats.submesh_model_types);
    Self::print_distribution(output, "Vertex formats", &stats.vertex_formats);
    Self::print_distribution(output, "Texture formats", &stats.texture_formats);
    Self::print_distribution(output, "Textures resolved by", &stats.texture_search_paths);
    Self::print_distribution(output, "Texture sizes", &stats.texture_sizes);
  }

  /// Prints one distribution, or nothing when it is empty.
  fn print_distribution<K: std::fmt::Display>(output: &OutputOptions, label: &str, counts: &BTreeMap<K, usize>) {
    if let Some(rendered) = ReportVerdict::format_distribution(counts) {
      xrf_output::info!(output, "{label}: {rendered}");
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_cli_core::arguments::FurtherRootsArgument;
  use xrf_cli_core::command::GenericCommand;
  use xrf_cli_core::command::command_testing::run_command_with_result;
  use xrf_testing::GeneratedTree;

  use super::VerifyCommand;

  fn roots(arguments: &[&str]) -> Vec<PathBuf> {
    FurtherRootsArgument::of(
      &VerifyCommand
        .init()
        .try_get_matches_from(arguments)
        .expect("expect the arguments to parse"),
    )
  }

  #[test]
  fn takes_every_root_it_is_given_in_order() {
    // Roots repeat and keep the order the engine reads them in.
    assert_eq!(
      roots(&["verify", "meshes", "--root", "base", "--root", "install"]),
      [PathBuf::from("base"), PathBuf::from("install")]
    );
  }

  #[test]
  fn sweeps_one_tree_when_no_root_is_named() {
    assert!(roots(&["verify", "meshes"]).is_empty());
  }

  #[test]
  fn refuses_a_root_that_does_not_open() {
    let tree: PathBuf = GeneratedTree::fill(
      "ogf-verify-roots",
      &[("meshes/notes.txt", "no visual"), ("textures.db0", "no archive")],
    )
    .expect("the tree is written");

    for (root, expected) in [("nowhere", "No root to search at"), ("textures.db0", "does not open")] {
      let (verdict, report) = run_command_with_result(
        &VerifyCommand,
        &[
          "verify",
          &tree.join("meshes").display().to_string(),
          "--root",
          &tree.join(root).display().to_string(),
        ]
        .map(String::from),
      );
      let error: String = verdict.expect_err("the root is refused").to_string();

      assert_eq!(report, None);
      assert!(error.contains(expected), "{error}");
    }
  }
}
