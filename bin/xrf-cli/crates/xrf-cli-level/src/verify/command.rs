use clap::{ArgMatches, Command};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_level::{LevelAiGraphVerifier, LevelAiGraphVerifyResult, LevelGeometryVerifier, LevelGeometryVerifyResult};
use xrf_math::Aabb;
use xrf_output::OutputOptions;
use xrf_report::{CheckReport, Report};

use crate::level_assets::LevelAssets;
use crate::level_selection::LevelSelection;
use crate::verify::level_separator_verifier::LevelSeparatorVerifier;
use crate::verify::report::LevelVerifyReport;

#[derive(Default)]
pub(crate) struct VerifyCommand;

impl GenericCommand for VerifyCommand {
  fn operation(&self) -> &'static str {
    "verify"
  }

  fn input(&self) -> CommandInput {
    LevelSelection::input()
  }

  fn declare(&self, command: Command) -> Command {
    LevelSelection::declare(command.about(
      "Verify that a compiled level's geometry can be drawn the way the renderer addresses it, that its AI map is a \
       graph the engine can walk, and that no space restrictor cuts that map apart",
    ))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let selection: LevelSelection = LevelSelection::of(matches)?;
    let output: OutputOptions = context.get_output().clone();

    // The mount outlives the assets that borrow from it, so it is taken before the level is opened.
    let assets: LevelAssets = selection.open()?;

    xrf_output::info!(output, "Verifying compiled level {}", assets.describe());

    let result: LevelGeometryVerifyResult = LevelGeometryVerifier::new(&assets).run();
    let ai: LevelAiGraphVerifyResult = LevelAiGraphVerifier::verify_source(&assets);
    let separators: CheckReport = LevelSeparatorVerifier::verify(&assets);
    let report: Report = Report::new(
      result
        .report
        .checks()
        .iter()
        .chain(ai.report.checks())
        .chain([&separators])
        .cloned()
        .collect::<Vec<CheckReport>>(),
    );

    Self::print_stats(&output, &result);
    Self::print_ai_stats(&output, &ai);
    ReportVerdict::print_findings(&output, &report);

    // Deposited before the verdict becomes an outcome, so a failing check still reports what explains it.
    context.set_result(|| LevelVerifyReport::new(&result.stats, ai.stats.as_ref(), &report))?;

    ReportVerdict::conclude(&output, &report, "Verification of the level")
  }
}

impl VerifyCommand {
  fn print_ai_stats(output: &OutputOptions, result: &LevelAiGraphVerifyResult) {
    let Some(stats) = &result.stats else {
      xrf_output::info!(output, "No AI map was checked");

      return;
    };

    xrf_output::info!(
      output,
      "AI map of {} nodes and {} links in {}: {} one-way to {} nodes, {} to themselves; {} parts, the largest {} nodes",
      stats.nodes,
      stats.links,
      xrf_units::format_duration(result.duration),
      stats.one_way_links,
      stats.one_way_nodes,
      stats.self_links,
      stats.components,
      stats.largest_component
    );
  }

  fn print_stats(output: &OutputOptions, result: &LevelGeometryVerifyResult) {
    xrf_output::info!(
      output,
      "Read {} visuals in {}, {} drawable and {} with a fast path",
      result.stats.visuals,
      xrf_units::format_duration(result.duration),
      result.stats.drawable_visuals,
      result.stats.fastpath_visuals
    );
    xrf_output::info!(
      output,
      "Addressed {} vertices and {} indices against a {} entry shader table",
      result.stats.vertices,
      result.stats.indices,
      result.stats.shader_entries
    );

    xrf_output::info!(
      output,
      "{} sectors joined by {} portals, named {} times between them",
      result.stats.sectors,
      result.stats.portals,
      result.stats.sector_portal_references
    );

    xrf_output::info!(
      output,
      "Sectors reach {} visuals, {} drawables reached by more than one, {} reached by none",
      result.stats.sector_visuals,
      result.stats.shared_drawables,
      result.stats.orphaned_drawables
    );

    xrf_output::info!(
      output,
      "{} static lights{}",
      result.stats.lights,
      if result.stats.has_sun {
        ", one of them the sun"
      } else {
        ", none of them a sun"
      }
    );

    if let Some(Aabb { min, max }) = &result.stats.bounds {
      xrf_output::info!(
        output,
        "Decoded geometry spans ({:.1}, {:.1}, {:.1}) to ({:.1}, {:.1}, {:.1}), widest texture coordinate {:.1} tiles",
        min.x,
        min.y,
        min.z,
        max.x,
        max.y,
        max.z,
        result.stats.widest_coordinate
      );
    }

    if result.stats.stray_normals > 0 {
      xrf_output::warning!(
        output,
        "{} decoded normals are not unit length, which a misread normal element would explain",
        result.stats.stray_normals
      );
    }

    for (layout, count) in &result.stats.layouts {
      xrf_output::verbose!(output, "Layout {layout}: {count} visuals");
    }

    for (model_type, count) in &result.stats.model_types {
      xrf_output::verbose!(output, "{model_type}: {count} visuals");
    }
  }
}
