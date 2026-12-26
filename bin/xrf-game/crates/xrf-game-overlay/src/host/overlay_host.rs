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

/// Host of the one egui interface over the game, built on the main thread and drawn as the renderer's UI overlay.
///
/// It owns the egui context, input, layout, images, the loading view, the notice, the paused banner and the toast.
/// Everything else is passed to each build (`OverlayContent`), and so are the holds on input (`OverlayHolds`), which
/// the host never stores.
pub struct OverlayHost {
  context: egui::Context,
  input: OverlayInput,
  /// Last toast, shown briefly while the drawer is shut.
  toast: Option<OverlayToast>,
  /// Last build's layout.
  work_area: OverlayWorkArea,
  started: Instant,
  images: OverlayImages,
  /// Image of the loading view, released when loading ends.
  loading_picture: Option<OverlayImageLease>,
  /// Copy made by the last build, not yet taken.
  copied: Option<OverlayCopy>,
  /// Last left click on the view, not yet taken.
  view_click: Option<OverlayViewClick>,
  /// Last build's times by part.
  build_times: OverlayBuildTimes,
}

impl OverlayHost {
  /// Creates the host from `setup` with egui's animations off, so tools show changes at once.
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

  /// Handles a platform event in `view` under `holds` and returns what happened to it.
  ///
  /// An event is kept while anything holds input, Escape requests the front hold to close, and otherwise the event
  /// passes to the game. Modifiers are always tracked.
  pub fn take(&mut self, event: &PlatformEvent, view: OverlayView, holds: OverlayHolds) -> OverlayTaken {
    self.input.take(event, view, holds)
  }

  /// Takes the keyboard from the focused field, as when the drawer closes.
  pub fn stop_text_input(&mut self) {
    self.context.memory_mut(egui::Memory::stop_text_input);
  }

  /// Shows `toast` from the next build, replacing the current one; an open drawer dismisses it, since its log shows the
  /// answer.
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

  /// Returns the images that screens show by URI, for the game to lease from.
  pub fn get_images(&self) -> &OverlayImages {
    &self.images
  }

  /// Shows `image` behind the loading view until a frame is built without loading.
  ///
  /// An image whose pixels do not match its size shows nothing.
  pub fn set_loading_picture(&mut self, image: &OverlayImage) {
    self.loading_picture = self.images.lease("loading_picture", image);
  }

  /// Takes the flag of a requested paste; the game then reads the clipboard and calls `paste`.
  pub fn take_paste_asked(&mut self) -> bool {
    self.input.take_paste_asked()
  }

  /// Pastes `text` into the focused field on the next build.
  pub fn paste(&mut self, text: String) {
    self.input.paste(text);
  }

  /// Takes the copy of the last build, for the game to write to the clipboard.
  pub fn take_copied(&mut self) -> Option<OverlayCopy> {
    self.copied.take()
  }

  /// Takes the last left click on the view, for the game to pick there; `None` when no click reached the view.
  pub fn take_view_click(&mut self) -> Option<OverlayViewClick> {
    self.view_click.take()
  }

  /// Returns the modifiers of the held keys.
  pub fn get_modifiers(&self) -> egui::Modifiers {
    self.input.get_modifiers()
  }

  /// Builds one frame with `content`, laid out from the top (`OverlayWorkArea`).
  ///
  /// While loading, the loading view covers everything but the strips and the notice. A left click on the free work
  /// area is kept for `take_view_click` while a picking hold is on and no level loads.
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

    // Only the loading view shows this image, so its texture is freed with it.
    if loading.is_none() {
      self.loading_picture = None;
    }

    // An open drawer already shows the answer in its log.
    if holds.is_drawer || self.toast.as_ref().is_some_and(|toast| !toast.is_shown(Instant::now())) {
      self.toast = None;
    }

    // Without a hold, a field could keep the keyboard but receive no typing.
    if !holds.is_any() {
      self.stop_text_input();
    }

    let is_picking: bool = holds.is_picking();
    // egui closes a popup on a click outside it and also passes the click to what lies beneath, so that click is not
    // for the view.
    let is_popup_open: bool = egui::Popup::is_any_open(&self.context);
    let image: Option<&str> = self.loading_picture.as_ref().map(OverlayImageLease::get_uri);
    let toast: Option<&OverlayToast> = self.toast.as_ref();
    let mut view_click: Option<egui::Pos2> = None;
    let mut work_area: OverlayWorkArea = OverlayWorkArea::default();
    let output: egui::FullOutput = self.context.run_ui(input, |ui| {
      match loading {
        Some(loading) => OverlayPartView::show_loading(ui, loading, image),
        None => content.show_back(ui),
      }

      content.show_top(ui);
      work_area.free = ui.available_rect_before_wrap();

      // Shown over the loading view too, so a user at the machine sees it from the start.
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
      // Panels start under the lower of the top left corner and the notice.
      let top: f32 = [corners.top_left, work_area.notice]
        .into_iter()
        .flatten()
        .map(|shown| shown.bottom())
        .fold(work_area.free.top(), f32::max);
      // In a window too short for both corners the panels' room is empty rather than inverted.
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

  /// Returns the position of a left click on `free` that hit no window, block or popup.
  ///
  /// The area is a single widget beneath all of them, so egui's hit test excludes their clicks.
  fn find_view_click(ui: &mut egui::Ui, free: egui::Rect) -> Option<egui::Pos2> {
    let response: egui::Response = ui.interact(free, egui::Id::unique("overlay_view"), egui::Sense::click());

    response
      .clicked_by(egui::PointerButton::Primary)
      .then(|| response.interact_pointer_pos())
      .flatten()
  }

  /// Keeps the last text copied in `commands`, or [`OverlayCopy::Unselected`] when a copy found no selection.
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
