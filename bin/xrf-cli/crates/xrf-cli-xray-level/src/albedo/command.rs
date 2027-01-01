use clap::{ArgMatches, Command};
use xray_level::LevelFile;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfError;
use xrf_material_xray_import::XrayTextureScope;
use xrf_output::OutputOptions;
use xrf_vfs::XrayLogicalPath;

use super::level_albedo_summary::LevelAlbedoSummary;
use super::level_albedo_survey::LevelAlbedoSurvey;
use super::report::LevelAlbedoReport;
use crate::albedo::albedo_outcome::AlbedoOutcome;
use crate::level_assets::LevelAssets;
use crate::level_selection::LevelSelection;

#[derive(Default)]
pub(crate) struct AlbedoCommand;

impl GenericCommand for AlbedoCommand {
  fn operation(&self) -> &'static str {
    "albedo"
  }

  fn input(&self) -> CommandInput {
    LevelSelection::input()
  }

  fn declare(&self, command: Command) -> Command {
    LevelSelection::declare(
      command
        .about("Measure the albedo of the base textures of a level's lit surfaces against the range of real materials"),
    )
  }

  /// Measures every base texture of the level's albedo-writing surfaces, decoded as the renderer decodes it.
  ///
  /// Outliers are counted rather than failed, because a painted texture is the game's art as shipped.
  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let selection: LevelSelection = LevelSelection::of(matches)?;
    let output: OutputOptions = context.get_output().clone();
    let assets: LevelAssets = selection.open()?;

    // The engine looks for textures beside the level and then in the shared tree, which only mounted roots hold.
    let LevelAssets::Asset { search, .. } = &assets else {
      return Err(
        XrfError::invalid(
          "The albedo report finds a level's textures through mounted roots: name it with --root and --level",
        )
        .into(),
      );
    };

    let bundle: Vec<u8> = assets.read(LevelFile::FILE_NAME)?.ok_or_else(|| {
      XrfError::not_found(format!(
        "Level bundle was not found: {}",
        assets.describe_file(LevelFile::FILE_NAME)
      ))
    })?;
    let level: LevelFile = LevelFile::read_from_bytes(bundle)?;
    let scope: XrayTextureScope = XrayTextureScope::of_level(XrayLogicalPath::new(&assets.describe())?);

    xrf_output::info!(output, "Measuring the albedo of compiled level {}", assets.describe());

    let survey: LevelAlbedoSurvey = LevelAlbedoSurvey::run(search, scope, &level);

    let summary: LevelAlbedoSummary = LevelAlbedoSummary::of(&survey);

    Self::print(&output, &survey, &summary);

    context.set_result(|| LevelAlbedoReport::new(assets.describe(), &survey, summary))?;

    Ok(())
  }
}

impl AlbedoCommand {
  fn print(output: &OutputOptions, survey: &LevelAlbedoSurvey, summary: &LevelAlbedoSummary) {
    xrf_output::info!(
      output,
      "{} surfaces, {} writing no albedo; {} base textures, {} measured",
      summary.surfaces,
      summary.unlit_surfaces,
      summary.textures,
      summary.measured
    );
    xrf_output::info!(
      output,
      "Against linear {} to {}: {} dark, {} within, {} bright; median albedo {:.3}, median coarse spread {:.2} stops",
      summary.floor,
      summary.ceiling,
      summary.dark,
      summary.within,
      summary.bright,
      summary.median_albedo,
      summary.median_coarse_spread
    );

    for texture in &survey.textures {
      match &texture.outcome {
        AlbedoOutcome::Measured { albedo } => xrf_output::verbose!(
          output,
          "{}: median {:.3} ({:.3} to {:.3}), {:.0}% dark, {:.0}% bright, spread {:.2} stops",
          texture.reference,
          albedo.median,
          albedo.low,
          albedo.high,
          albedo.dark_share * 100.0,
          albedo.bright_share * 100.0,
          albedo.coarse_spread
        ),
        AlbedoOutcome::Missing => xrf_output::warning!(output, "{}: no root holds it", texture.reference),
        AlbedoOutcome::Unread { reason } => xrf_output::warning!(output, "{}: {}", texture.reference, reason),
        AlbedoOutcome::Empty => {
          xrf_output::verbose!(output, "{}: its alpha test keeps no texel", texture.reference);
        }
      }
    }
  }
}
