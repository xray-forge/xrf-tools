use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use clap::ArgMatches;
use xrf_cli_core::terminal::CliJob;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};
use xrf_image::RgbaImage;
use xrf_level_map_renderer::{
  LevelMapDrawing, LevelMapFormat, LevelMapLook, LevelMapPicture, LevelMapPlan, LevelMapRequest, LevelMapSource,
  LevelMapTree,
};
use xrf_output::OutputOptions;
use xrf_world::WorldLevelFindings;

use crate::arguments::{LevelMapOutputArguments, LevelMapRequestArguments};
use crate::level_map_rendering::LevelMapRendering;
use crate::render_map::drawn_level_map::DrawnLevelMap;
use crate::render_map::level_map_report::LevelMapReport;
use crate::render_map::level_map_target::LevelMapTarget;

/// Maps drawn one after another through one renderer. Each level is opened, drawn, written and released before the
/// next, so the memory of a run stops growing after a few levels.
pub(crate) struct LevelMapRun<'a> {
  pub matches: &'a ArgMatches,
  pub output: &'a OutputOptions,
  pub tree: LevelMapTree,
  pub look: &'a LevelMapLook,
  pub directory: &'a Path,
  /// Renderer of the maps; `None` in a dry run, which only plans them.
  pub rendering: Option<LevelMapRendering>,
}

impl LevelMapRun<'_> {
  /// Draws and writes the map of `target`, or only plans it when there is no renderer.
  ///
  /// # Errors
  ///
  /// Returns an error when the level cannot be opened, the request describes no map of it, the game lacks the weather
  /// asked for, or the map cannot be drawn or written.
  pub(crate) fn draw(&mut self, target: &LevelMapTarget) -> XrfResult<LevelMapReport> {
    let started_at: Instant = Instant::now();
    let LevelMapTarget {
      level,
      source,
      area,
      file,
    } = target;
    let destination: PathBuf = self.directory.join(file);
    let source: LevelMapSource = self.tree.open(source.clone())?;
    let request: LevelMapRequest = LevelMapRequestArguments::of(self.matches, *area, &source.get_volume()?);
    let format: LevelMapFormat = LevelMapOutputArguments::get_format(self.matches);
    let plan: LevelMapPlan = request.plan()?.with_format(format);
    let weather: Option<String> = source.choose_weather(self.look.weather.as_deref())?;

    xrf_output::info!(
      self.output,
      "Map of {level}: {}x{} pixels in {} tiles, {:.2} m a pixel, from {},{} to {},{}, heights {:.1} to {:.1} m, \
       weather {}",
      plan.width,
      plan.height,
      plan.tiles,
      plan.metres_per_pixel,
      request.area.min_x,
      request.area.min_z,
      request.area.max_x,
      request.area.max_z,
      request.bottom,
      request.top,
      weather.as_deref().unwrap_or("none")
    );

    let drawn: Option<DrawnLevelMap> = if let Some(rendering) = &mut self.rendering {
      let LevelMapDrawing { map, findings, .. } = rendering
        .get_maps()
        .render(&CliJob::for_output(self.output), &source, request)?
        .ok_or_else(|| XrfError::internal("The map was cancelled, which nothing here can do"))?;

      let mut picture: RgbaImage = LevelMapPicture::resize(map, format, request.long_side);

      if let Some(backdrop) = LevelMapOutputArguments::get_backdrop(self.matches) {
        LevelMapPicture::flatten_onto(&mut picture, backdrop);
      }

      StagedFile::write_creating_directories(&destination, &LevelMapPicture::encode(picture, format)?)?;

      let duration: Duration = started_at.elapsed();

      self.print_findings(level, &findings);
      xrf_output::success!(
        self.output,
        "Drew {} in {}",
        format_path(&destination),
        xrf_units::format_duration(duration)
      );

      Some(DrawnLevelMap { duration, findings })
    } else {
      xrf_output::success!(self.output, "Would write {}", format_path(&destination));

      None
    };

    Ok(LevelMapReport::new(level, &destination, &request, plan, weather, drawn))
  }

  /// Warns about the parts of `level` that its map lacks.
  fn print_findings(&self, level: &str, findings: &WorldLevelFindings) {
    let WorldLevelFindings {
      skipped,
      sectors,
      models,
    } = findings;

    for failure in sectors.iter().chain(models) {
      xrf_output::warning!(
        self.output,
        "The map of {level} lacks {}: {}",
        failure.name,
        failure.reason
      );
    }

    if !skipped.is_empty() {
      xrf_output::warning!(
        self.output,
        "The map of {level} lacks {} parts of the level's geometry, which --report lists",
        skipped.len()
      );
    }
  }
}
