use std::time::Instant;

use xrf_game_platform::PlatformEvent;

use crate::content::overlay_content::OverlayContent;
use crate::content::overlay_corners::OverlayCorners;
use crate::content::overlay_work_area::OverlayWorkArea;
use crate::host::overlay_build::OverlayBuild;
use crate::host::overlay_build_times::OverlayBuildTimes;
use crate::host::overlay_copy::OverlayCopy;
use crate::host::overlay_frame::OverlayFrame;
use crate::host::overlay_setup::OverlaySetup;
use crate::input::overlay_holds::OverlayHolds;
use crate::input::overlay_input::OverlayInput;
use crate::input::overlay_taken::OverlayTaken;
use crate::input::overlay_view::OverlayView;
use crate::input::overlay_view_click::OverlayViewClick;
use crate::paint::overlay_paint::OverlayPaint;
use crate::part::overlay_image::OverlayImage;
use crate::part::overlay_image_lease::OverlayImageLease;
use crate::part::overlay_images::OverlayImages;
use crate::part::overlay_part_view::OverlayPartView;
use crate::part::overlay_toast::OverlayToast;

/// The one egui interface over the game, built on the main thread from platform events and sent to the renderer's UI
/// overlay pass as meshes, the one overlay the view takes. It owns the egui context, the input on its way in, the
/// work area's layout, the images screens show by URI, the loading view, the notice, the paused banner and the toast;
/// everything else is lent to each build (`OverlayContent`). It holds no state of what holds input: the game says it on
/// each event and build (`OverlayHolds`), and Escape asks the hold in front closed for its owner to close.
pub struct OverlayHost {
  context: egui::Context,
  input: OverlayInput,
  /// Last toast given, shown briefly while the drawer is shut.
  toast: Option<OverlayToast>,
  /// Last build's layout.
  work_area: OverlayWorkArea,
  started: Instant,
  images: OverlayImages,
  /// Loading view image, let go when loading ends.
  loading_picture: Option<OverlayImageLease>,
  /// What the last build copied, not yet taken.
  copied: Option<OverlayCopy>,
  /// Last left click on the view, not yet taken.
  view_click: Option<OverlayViewClick>,
  /// Last build's times by part.
  build_times: OverlayBuildTimes,
}

impl OverlayHost {
  /// Creates the host by `setup`, with no animations: a tool's interface shows what changed at once, with no fades
  /// or slides to wait through.
  pub fn new(setup: OverlaySetup) -> Self {
    let context: egui::Context = egui::Context::default();

    context.all_styles_mut(|style| style.animation_time = 0.0);
    context.options_mut(|options| options.max_passes = setup.passes);

    Self {
      images: OverlayImages::new(&context),
      context,
      input: OverlayInput::new(setup.ignored_text),
      toast: None,
      work_area: OverlayWorkArea::default(),
      started: Instant::now(),
      loading_picture: None,
      copied: None,
      view_click: None,
      build_times: OverlayBuildTimes::default(),
    }
  }

  /// Handles a platform event in `view` under `holds`, as `OverlayTaken` says: kept while anything holds, Escape asking
  /// the hold in front closed, else passed to the game. Modifiers are tracked whatever holds.
  pub fn take(&mut self, event: &PlatformEvent, view: OverlayView, holds: OverlayHolds) -> OverlayTaken {
    self.input.take(event, view, holds)
  }

  /// Takes the keyboard from every field, dropping its typing, as a drawer closing returns it to its line.
  pub fn stop_text_input(&mut self) {
    self.context.memory_mut(egui::Memory::stop_text_input);
  }

  /// Shows `toast` from the next build, replacing any current one; let go while the drawer is open, since its log shows
  /// the answer.
  pub fn toast(&mut self, toast: OverlayToast) {
    self.toast = Some(toast);
  }

  /// Returns the last build's layout.
  pub fn get_work_area(&self) -> OverlayWorkArea {
    self.work_area
  }

  /// Returns the last build's times: egui run, then tessellation and painting; zero before the first.
  pub fn get_build_times(&self) -> OverlayBuildTimes {
    self.build_times
  }

  /// Returns the images screens show by URI, for the game to lease what its screens show.
  pub fn get_images(&self) -> &OverlayImages {
    &self.images
  }

  /// Shows `image` behind the loading view, none when its pixels do not fill its size; let go once a frame is built
  /// without loading.
  pub fn set_loading_picture(&mut self, image: &OverlayImage) {
    self.loading_picture = self.images.lease("loading_picture", image);
  }

  /// Takes whether a paste was asked, for the game to read the clipboard, as SDL keeps it, and call `paste`.
  pub fn take_paste_asked(&mut self) -> bool {
    self.input.take_paste_asked()
  }

  /// Pastes `text` into the focused field on the next build.
  pub fn paste(&mut self, text: String) {
    self.input.paste(text);
  }

  /// Takes what the last build copied, for the game to write to the clipboard.
  pub fn take_copied(&mut self) -> Option<OverlayCopy> {
    self.copied.take()
  }

  /// Takes the last left click on the view, for the game to pick there; `None` when every click hit the overlay.
  pub fn take_view_click(&mut self) -> Option<OverlayViewClick> {
    self.view_click.take()
  }

  /// Returns the modifiers of the held keys.
  pub fn get_modifiers(&self) -> egui::Modifiers {
    self.input.get_modifiers()
  }

  /// Builds one frame of `build` with `content` lent, laid out from the top (`OverlayWorkArea`): the content's strips,
  /// then its corners, its screens, the notice beside the top left corner, the paused banner centred on the screen,
  /// the panels' room between, the content's front, and a toast at the bottom while the drawer is shut. While loading,
  /// the loading view covers everything but the strips and the notice. A left click on the free work area is kept for
  /// `take_view_click` while a picking hold is on and no load shows.
  pub fn build(&mut self, build: OverlayBuild<'_>, content: &mut dyn OverlayContent) -> OverlayFrame {
    let began: Instant = Instant::now();
    let OverlayBuild {
      view,
      holds,
      loading,
      notice,
      is_paused,
    } = build;
    let scale: f32 = view.get_scale();
    let mut input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(view.width as f32 / scale, view.height as f32 / scale),
      )),
      time: Some(self.started.elapsed().as_secs_f64()),
      events: self.input.take_events(),
      focused: true,
      ..egui::RawInput::default()
    };

    if let Some(viewport) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
      viewport.native_pixels_per_point = Some(scale);
    } else {
      input.viewports.insert(
        egui::ViewportId::ROOT,
        egui::ViewportInfo {
          native_pixels_per_point: Some(scale),
          ..egui::ViewportInfo::default()
        },
      );
    }

    // The image is the loading view's alone: let go with it, its texture freed.
    if loading.is_none() {
      self.loading_picture = None;
    }

    // Gone in its time, as the game builds on a clock, input or none; and gone once the drawer shows the answer.
    if holds.is_drawer || self.toast.as_ref().is_some_and(|toast| !toast.is_shown(Instant::now())) {
      self.toast = None;
    }

    // With nothing holding, no field keeps the keyboard it can no longer be typed into.
    if !holds.is_any() {
      self.stop_text_input();
    }

    let is_picking: bool = holds.is_picking();
    // A click that closes a menu or a list is the popup's, not the view's: egui closes a popup on the click outside it
    // and hands the click on to what lies under it.
    let is_popup_open: bool = egui::Popup::is_any_open(&self.context);
    let image: Option<&str> = self.loading_picture.as_ref().map(OverlayImageLease::get_uri);
    let toast: Option<&OverlayToast> = self.toast.as_ref();
    let mut view_click: Option<egui::Pos2> = None;
    let mut work_area: OverlayWorkArea = OverlayWorkArea::default();
    let output: egui::FullOutput = self.context.run_ui(input, |ui| {
      // Painted first, so the strips show over it.
      match loading {
        Some(loading) => OverlayPartView::show_loading(ui, loading, image),
        None => content.show_back(ui),
      }

      content.show_top(ui);
      // What the strips leave, the one work area everything below them takes.
      work_area.free = ui.available_rect_before_wrap();

      // Over the load's view too: whoever sits at the machine is told from the start.
      if loading.is_some() {
        work_area.notice = notice.map(|notice| OverlayPartView::show_notice(ui, work_area.free, None, notice));

        return;
      }

      let corners: OverlayCorners = content.show_corners(ui, work_area.free);

      work_area.corners = corners;
      content.show_screens(ui, corners);
      work_area.notice =
        notice.map(|notice| OverlayPartView::show_notice(ui, work_area.free, corners.top_left, notice));
      work_area.pause = is_paused.then(|| OverlayPartView::show_pause(ui));
      // The panels start under the lower of the top left corner and the notice, so they cover neither.
      let top: f32 = [corners.top_left, work_area.notice]
        .into_iter()
        .flatten()
        .map(|shown| shown.bottom())
        .fold(work_area.free.top(), f32::max);
      // A window too short for both corners leaves the panels no height, never a work area turned upside down.
      let bottom: f32 = corners
        .bottom_right
        .map_or(work_area.free.bottom(), |corner| corner.top())
        .max(top);

      work_area.panels = egui::Rect::from_x_y_ranges(work_area.free.x_range(), top..=bottom);
      content.show_panels(ui, work_area.panels);
      content.show_front(ui);

      if let Some(toast) = toast {
        OverlayPartView::show_toast(ui, work_area.free, toast);
      }

      if is_picking && !is_popup_open {
        view_click = Self::find_view_click(ui, work_area.free);
      }
    });
    let ran: Instant = Instant::now();

    self.work_area = work_area;
    self.view_click = view_click
      .map(|at| OverlayViewClick { x: at.x, y: at.y })
      .or(self.view_click);
    self.take_copy(&output.platform_output.commands);

    let pixels_per_point: f32 = output.pixels_per_point;
    let primitives: Vec<egui::ClippedPrimitive> = self.context.tessellate(output.shapes, pixels_per_point);
    let frame: OverlayFrame = OverlayFrame {
      textures: OverlayPaint::create_textures(output.textures_delta),
      ui_overlay: OverlayPaint::create_ui_overlay(primitives, pixels_per_point),
    };

    self.build_times = OverlayBuildTimes {
      run: ran.saturating_duration_since(began),
      tessellation: ran.elapsed(),
    };

    frame
  }

  /// Returns where a left click landed on `free`, the area the strips leave, using egui's hit test. The area is one
  /// widget beneath every window, block and popup, so clicks on those never count.
  fn find_view_click(ui: &mut egui::Ui, free: egui::Rect) -> Option<egui::Pos2> {
    let response: egui::Response = ui.interact(free, egui::Id::unique("overlay_view"), egui::Sense::click());

    response
      .clicked_by(egui::PointerButton::Primary)
      .then(|| response.interact_pointer_pos())
      .flatten()
  }

  /// Keeps what the build copied from egui `commands`: the last copied text, else `OverlayCopy::Unselected` when a
  /// copy was asked.
  fn take_copy(&mut self, commands: &[egui::OutputCommand]) {
    let copied: Option<String> = commands.iter().rev().find_map(|command| match command {
      egui::OutputCommand::CopyText(text) => Some(text.clone()),
      _ => None,
    });
    let is_copy_asked: bool = self.input.take_copy_asked();

    if let Some(text) = copied {
      self.copied = Some(OverlayCopy::Text(text));
    } else if is_copy_asked {
      self.copied = Some(OverlayCopy::Unselected);
    }
  }
}
