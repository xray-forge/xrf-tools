use std::path::PathBuf;
use std::time::{Duration, Instant};

use clap::ArgMatches;
use xrf_cli_core::terminal::CliJob;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::StagedBatch;
use xrf_image::{RgbaImage, imageops};
use xrf_level_map_renderer::{
  AnnotationCanvas, AnnotationPicture, LevelAnnotations, LevelMapDrawing, LevelMapFormat, LevelMapLook,
  LevelMapPicture, LevelMapPlan, LevelMapRequest, LevelMapSource, LevelMapTree,
};
use xrf_level_presentation::LevelObjectKind;
use xrf_level_source::{LevelMapArea, UnreadableLevelFile};
use xrf_output::OutputOptions;
use xrf_world::WorldLevelFindings;

use crate::arguments::{LevelMapAnnotationArguments, LevelMapOutputArguments, LevelMapRequestArguments};
use crate::level_map_rendering::LevelMapRendering;
use crate::render_map::drawn_annotations::DrawnAnnotations;
use crate::render_map::drawn_level_map::DrawnLevelMap;
use crate::render_map::failed_level_map::FailedLevelMap;
use crate::render_map::level_map_report::LevelMapReport;
use crate::render_map::level_map_results::LevelMapResults;
use crate::render_map::level_map_target::LevelMapTarget;

/// Maps drawn one after another through one renderer. Each level is opened, drawn, written and released before the
/// next, so the memory of a run stops growing after a few levels.
pub(crate) struct LevelMapRun<'a> {
  pub matches: &'a ArgMatches,
  pub output: &'a OutputOptions,
  pub tree: LevelMapTree,
  pub look: &'a LevelMapLook,
  /// Renderer of the maps; `None` in a dry run, which only plans them.
  pub rendering: Option<LevelMapRendering>,
}

impl LevelMapRun<'_> {
  /// Draws the map of each of `targets`. One that fails leaves the others to be drawn, but for a failure of the
  /// renderer, which is not the level's fault and would fail every later level too.
  pub(crate) fn draw_all(&mut self, targets: &[LevelMapTarget]) -> LevelMapResults {
    let mut results: LevelMapResults = LevelMapResults::default();

    for target in targets {
      match self.draw(target) {
        Ok(map) => results.maps.push(map),
        Err(error) => {
          let is_fatal: bool = matches!(error, XrfError::Internal { .. });

          // The error of the only level ends the command, which prints it.
          if targets.len() > 1 {
            xrf_output::failure!(self.output, "No map of {}: {error}", target.level);
          }

          results.failures.push(FailedLevelMap {
            level: target.level.clone(),
            error,
          });

          if is_fatal {
            break;
          }
        }
      }
    }

    results
  }

  /// Draws and writes the map of `target`, or only plans it when there is no renderer.
  ///
  /// # Errors
  ///
  /// Returns an error when the level cannot be opened, the request describes no map of it, the game lacks the weather
  /// asked for, the objects to annotate cannot be read, or the map cannot be drawn or written.
  pub(crate) fn draw(&mut self, target: &LevelMapTarget) -> XrfResult<LevelMapReport> {
    let started_at: Instant = Instant::now();
    let LevelMapTarget {
      level,
      source,
      area,
      files,
    } = target;
    let source: LevelMapSource = self.tree.open(source.clone())?;
    let request: LevelMapRequest = LevelMapRequestArguments::of(self.matches, *area, &source.get_volume()?);
    let format: LevelMapFormat = LevelMapOutputArguments::get_format(self.matches);
    let plan: LevelMapPlan = request.plan()?.with_format(format);
    let weather: Option<String> = source.choose_weather(self.look.weather.as_deref())?;
    let annotations: Option<DrawnAnnotations> = self.draw_annotations(&source, request.area, &plan)?;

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

    for UnreadableLevelFile { reason, .. } in annotations.iter().flat_map(|it| &it.unreadable) {
      xrf_output::warning!(self.output, "The map of {level} lacks some marks: {reason}");
    }

    let svg: Option<&str> = annotations.as_ref().map(|it| it.svg.as_str());
    let drawn: Option<DrawnLevelMap> = if let Some(rendering) = &mut self.rendering {
      let LevelMapDrawing { map, findings, .. } = rendering
        .get_maps()
        .render(&CliJob::for_output(self.output), &source, request)?
        .ok_or_else(|| XrfError::internal("The map was cancelled, which nothing here can do"))?;

      let annotations_path: Option<PathBuf> = files.get_annotations_path();
      // Annotations without a file of their own are drawn into the map.
      let over: Option<&str> = svg.filter(|_| annotations_path.is_none());
      let picture: RgbaImage = Self::compose(self.matches, map, request.long_side, over)?;

      // Together, so that no map is left beside annotations of another.
      let batch: StagedBatch = StagedBatch::default();

      batch.stage_creating_directories(&files.get_map_path(), &LevelMapPicture::encode(picture, format)?)?;

      if let (Some(path), Some(svg)) = (&annotations_path, svg) {
        batch.stage(path, svg.as_bytes())?;
      }

      batch.publish()?;

      let duration: Duration = started_at.elapsed();

      self.print_findings(level, &findings);
      xrf_output::success!(
        self.output,
        "Drew {} in {}",
        files,
        xrf_units::format_duration(duration)
      );

      Some(DrawnLevelMap { duration, findings })
    } else {
      xrf_output::success!(self.output, "Would write {files}");

      None
    };

    let unreadable: Vec<UnreadableLevelFile> = annotations.map_or_else(Vec::new, |it| it.unreadable);

    Ok(LevelMapReport::new(target, unreadable, &request, plan, weather, drawn))
  }

  /// Makes the picture of the file from the drawn `map`: resized, with the annotations `over` it, on the backdrop.
  ///
  /// # Errors
  ///
  /// Returns an error when the annotations cannot be rasterised.
  pub(crate) fn compose(
    matches: &ArgMatches,
    map: RgbaImage,
    long_side: u32,
    over: Option<&str>,
  ) -> XrfResult<RgbaImage> {
    let mut picture: RgbaImage = LevelMapPicture::resize(map, LevelMapOutputArguments::get_format(matches), long_side);

    if let Some(svg) = over {
      let annotations: RgbaImage = AnnotationPicture::rasterise(svg, picture.dimensions())?;

      imageops::overlay(&mut picture, &annotations, 0, 0);
    }

    if let Some(backdrop) = LevelMapOutputArguments::get_backdrop(matches) {
      LevelMapPicture::flatten_onto(&mut picture, backdrop);
    }

    Ok(picture)
  }

  /// Draws the annotations asked for over the map of `area` that `plan` describes; `None` when none are.
  fn draw_annotations(
    &self,
    source: &LevelMapSource,
    area: LevelMapArea,
    plan: &LevelMapPlan,
  ) -> XrfResult<Option<DrawnAnnotations>> {
    let kinds: Vec<LevelObjectKind> = LevelMapAnnotationArguments::get_kinds(self.matches);

    if kinds.is_empty() {
      return Ok(None);
    }

    let annotations: LevelAnnotations = source.read_annotations()?;
    let unreadable: Vec<UnreadableLevelFile> = annotations.list_unreadable(&kinds);
    let canvas: AnnotationCanvas = AnnotationCanvas {
      area,
      width: plan.width,
      height: plan.height,
      kinds,
      is_labelled: LevelMapAnnotationArguments::is_labelled(self.matches),
    };

    Ok(Some(DrawnAnnotations {
      svg: canvas.draw(&annotations),
      unreadable,
    }))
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
