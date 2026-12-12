use std::collections::BTreeSet;
use std::time::Instant;

use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformScancode};

use crate::console::developer_console::DeveloperConsole;
use crate::input::developer_keys::DeveloperKeys;
use crate::layer::developer_build::DeveloperBuild;
use crate::layer::developer_build_times::DeveloperBuildTimes;
use crate::layer::developer_frame::DeveloperFrame;
use crate::layer::developer_image::DeveloperImage;
use crate::layer::developer_loading::DeveloperLoading;
use crate::layer::developer_toast::DeveloperToast;
use crate::layer::developer_view::DeveloperView;
use crate::layer::developer_view_click::DeveloperViewClick;
use crate::layer::developer_work_area::DeveloperWorkArea;
use crate::main_menu::developer_main_menu::DeveloperMainMenu;
use crate::main_menu::developer_main_menu_view::DeveloperMainMenuView;
use crate::menu_bar::developer_menu_bar_view::DeveloperMenuBarView;
use crate::overlay::developer_overlay_room::DeveloperOverlayRoom;
use crate::paint::developer_paint::DeveloperPaint;
use crate::panel::developer_panels::DeveloperPanels;

/// Developer layer: an egui interface over the game, built on the main thread from platform events and sent to the
/// renderer's UI overlay pass as meshes, the one overlay the view takes. It always shows the frame readout top left and
/// camera readout bottom right, plus the player's screens under all else (`DeveloperOverlay`), lent panels
/// (`DeveloperPanels`), a game notice top right, the tools mode menu bar, the console drawer below it and the game's
/// main menu. While the menu bar, drawer, a player's screen or the main menu is on it takes keyboard and mouse, keeping
/// left clicks on the view for game picking in the first two.
pub struct DeveloperLayer {
  context: egui::Context,
  /// Input not yet passed to egui, in order.
  events: Vec<egui::Event>,
  /// Held modifier keys.
  held: BTreeSet<PlatformScancode>,
  console: DeveloperConsole,
  panels: DeveloperPanels,
  is_open: bool,
  /// Whether tools mode is on, as the game holds it.
  is_tools: bool,
  /// Tools mode requested by its key or Escape since the last take, for the game to set.
  tools_asked: Option<bool>,
  /// Whether the game's main menu shows, as the game holds it.
  is_menu: bool,
  /// Whether a player's screen taking clicks shows, such as the inventory window, as the game holds it.
  is_screen: bool,
  /// Whether Escape asked the screen closed since the last take.
  is_screen_close_asked: bool,
  /// Whether Escape asked the menu closed since the last take.
  is_menu_close_asked: bool,
  /// Whether the pause key requested a pause toggle since the last take.
  is_pause_asked: bool,
  /// Last answer of a menu bar or panel line, shown briefly while the drawer is closed.
  toast: Option<DeveloperToast>,
  /// Last build's layout.
  work_area: DeveloperWorkArea,
  started: Instant,
  /// Loading view image, dropped when loading ends.
  loading_picture: Option<egui::TextureHandle>,
  /// Whether a copy was requested since the last build; `is_paste_asked` tracks pastes since the last take.
  is_copy_asked: bool,
  is_paste_asked: bool,
  /// Text the last build copied, not yet taken.
  copied: Option<String>,
  /// Last left click on the view, not yet taken.
  view_click: Option<DeveloperViewClick>,
  /// Last build's times by part.
  build_times: DeveloperBuildTimes,
}

impl Default for DeveloperLayer {
  fn default() -> Self {
    let context: egui::Context = egui::Context::default();

    // A tool's interface: it shows what changed at once, with no fades or slides to wait through.
    context.all_styles_mut(|style| style.animation_time = 0.0);
    context.options_mut(|options| options.max_passes = DeveloperPanels::PASSES);

    Self {
      context,
      events: Vec::new(),
      held: BTreeSet::new(),
      console: DeveloperConsole::default(),
      panels: DeveloperPanels::default(),
      is_open: false,
      is_tools: false,
      tools_asked: None,
      is_screen: false,
      is_screen_close_asked: false,
      is_menu: false,
      is_menu_close_asked: false,
      is_pause_asked: false,
      toast: None,
      work_area: DeveloperWorkArea::default(),
      started: Instant::now(),
      loading_picture: None,
      is_copy_asked: false,
      is_paste_asked: false,
      copied: None,
      view_click: None,
      build_times: DeveloperBuildTimes::default(),
    }
  }
}

impl DeveloperLayer {
  /// Window height share of the open console drawer.
  const CONSOLE_SHARE: f32 = 0.4;

  /// What the paused banner says.
  const PAUSED: &'static str = "PAUSED";

  /// Returns the last build's times: egui run, then tessellation and painting; zero before the first.
  pub fn get_build_times(&self) -> DeveloperBuildTimes {
    self.build_times
  }

  /// Returns whether the console is open.
  pub fn is_open(&self) -> bool {
    self.is_open
  }

  /// Returns whether tools mode is on, as last set.
  pub fn is_tools(&self) -> bool {
    self.is_tools
  }

  /// Returns whether the main menu shows, as last set.
  pub fn is_menu(&self) -> bool {
    self.is_menu
  }

  /// Returns whether a player's screen shows, as last set.
  pub fn is_screen(&self) -> bool {
    self.is_screen
  }

  /// Returns whether keys reach the player's screen: it shows, with the drawer shut and tools mode off, which come
  /// before it as Escape takes them. A screen's own key closes it only then, never one typed into the console.
  pub fn is_screen_in_front(&self) -> bool {
    self.is_screen && !self.is_open && !self.is_tools
  }

  /// Returns whether the layer holds keyboard and mouse: drawer open, tools mode on, a player's screen or the main
  /// menu showing.
  pub fn is_holding(&self) -> bool {
    self.is_open || self.is_tools || self.is_screen || self.is_menu
  }

  /// Sets tools mode as the game holds it; turning it off with nothing else holding releases any panel field's
  /// keyboard.
  pub fn set_tools(&mut self, is_tools: bool) {
    self.is_tools = is_tools;

    if !self.is_holding() {
      self.context.memory_mut(egui::Memory::stop_text_input);
    }
  }

  /// Sets whether the main menu shows, as the game holds it; while it does the layer holds keyboard and mouse.
  pub fn set_menu(&mut self, is_menu: bool) {
    self.is_menu = is_menu;

    if !self.is_holding() {
      self.context.memory_mut(egui::Memory::stop_text_input);
    }
  }

  /// Sets whether a player's screen taking clicks shows, as the game holds it; while it does the layer holds keyboard
  /// and mouse.
  pub fn set_screen(&mut self, is_screen: bool) {
    self.is_screen = is_screen;

    if !self.is_holding() {
      self.context.memory_mut(egui::Memory::stop_text_input);
    }
  }

  /// Takes whether Escape asked the player's screen closed, for the game to close.
  pub fn take_screen_close_asked(&mut self) -> bool {
    std::mem::take(&mut self.is_screen_close_asked)
  }

  /// Takes whether Escape asked the main menu closed, for the game to run as `menu off`.
  pub fn take_menu_close_asked(&mut self) -> bool {
    std::mem::take(&mut self.is_menu_close_asked)
  }

  /// Takes the tools mode its key or Escape requested, for the game to apply as `tools on|off`.
  pub fn take_tools_asked(&mut self) -> Option<bool> {
    self.tools_asked.take()
  }

  /// Takes whether the pause key requested a pause toggle, as `pause` does.
  pub fn take_pause_asked(&mut self) -> bool {
    std::mem::take(&mut self.is_pause_asked)
  }

  /// Shows `toast` from the next build, replacing any current one; nothing while the drawer is open, since its log
  /// shows the answer.
  pub fn toast(&mut self, toast: DeveloperToast) {
    if !self.is_open {
      self.toast = Some(toast);
    }
  }

  /// Returns the last build's layout.
  pub fn get_work_area(&self) -> DeveloperWorkArea {
    self.work_area
  }

  pub fn get_console_mut(&mut self) -> &mut DeveloperConsole {
    &mut self.console
  }

  /// Returns panel window state: positions and close-button closes.
  pub fn get_panels_mut(&mut self) -> &mut DeveloperPanels {
    &mut self.panels
  }

  /// Shows `image` behind the loading view; dropped once a frame is built without loading.
  pub fn set_loading_picture(&mut self, image: &DeveloperImage) {
    let size: [usize; 2] = [image.width as usize, image.height as usize];
    let image: egui::ColorImage = egui::ColorImage::from_rgba_unmultiplied(size, &image.rgba);

    self.loading_picture = Some(self.context.load_texture(
      "developer_loading_picture",
      image,
      egui::TextureOptions::LINEAR,
    ));
  }

  /// Handles a platform event in `view`, returning whether the layer kept it from the game. Console, tools and pause
  /// keys are always kept; keys, text and mouse are kept while the drawer, tools mode, a player's screen or the main
  /// menu is on. Escape closes the drawer, else turns tools mode off, else asks the screen closed, else the main menu,
  /// else passes to the game; modifiers are always tracked.
  pub fn take(&mut self, event: &PlatformEvent, view: DeveloperView) -> bool {
    self.follow_modifiers(&event.kind);

    match &event.kind {
      PlatformEventKind::Key {
        scancode: DeveloperKeys::CONSOLE,
        is_down,
        is_repeat,
      } => {
        if *is_down && !*is_repeat {
          self.is_open = !self.is_open;
          self.close_console_if_closed();
        }

        true
      }
      PlatformEventKind::Key {
        scancode: DeveloperKeys::TOOLS,
        is_down,
        is_repeat,
      } => {
        if *is_down && !*is_repeat {
          self.tools_asked = Some(!self.is_tools);
        }

        true
      }
      PlatformEventKind::Key {
        scancode: DeveloperKeys::PAUSE,
        is_down,
        is_repeat,
      } => {
        if *is_down && !*is_repeat {
          self.is_pause_asked = true;
        }

        true
      }
      _ if !self.is_holding() => false,
      PlatformEventKind::Key {
        scancode: DeveloperKeys::CLOSE,
        is_down: true,
        ..
      } => {
        if self.is_open {
          self.is_open = false;
          self.close_console_if_closed();
        } else if self.is_tools {
          self.tools_asked = Some(false);
        } else if self.is_screen {
          self.is_screen_close_asked = true;
        } else {
          self.is_menu_close_asked = true;
        }

        true
      }
      PlatformEventKind::Key {
        scancode,
        is_down,
        is_repeat,
      } => {
        if let Some(key) = DeveloperKeys::get_key(*scancode) {
          let modifiers: egui::Modifiers = self.get_modifiers();

          self.events.push(egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: *is_down,
            repeat: *is_repeat,
            modifiers,
          });

          if *is_down && modifiers.command {
            self.take_clipboard_key(key);
          }
        }

        true
      }
      PlatformEventKind::Text { text } => {
        // The console key's own character arrives as text with it; it opens the console, not types into it.
        let text: String = text
          .chars()
          .filter(|character| !matches!(character, '`' | '~'))
          .collect();

        if !text.is_empty() {
          self.events.push(egui::Event::Text(text));
        }

        true
      }
      PlatformEventKind::MouseMoved { position, .. } => {
        // Motion that names no place leaves egui's pointer where it was.
        if let Some(pointer) = position {
          self
            .events
            .push(egui::Event::PointerMoved(view.to_points(pointer.x, pointer.y)));
        }

        true
      }
      PlatformEventKind::MouseButton { button, is_down, x, y } => {
        let button: egui::PointerButton = match button {
          PlatformMouseButton::Left => egui::PointerButton::Primary,
          PlatformMouseButton::Right => egui::PointerButton::Secondary,
          PlatformMouseButton::Middle => egui::PointerButton::Middle,
          PlatformMouseButton::Back => egui::PointerButton::Extra1,
          PlatformMouseButton::Forward => egui::PointerButton::Extra2,
        };

        self.events.push(egui::Event::PointerButton {
          pos: view.to_points(*x, *y),
          button,
          pressed: *is_down,
          modifiers: self.get_modifiers(),
        });

        true
      }
      PlatformEventKind::MouseWheel { dx, dy } => {
        self.events.push(egui::Event::MouseWheel {
          unit: egui::MouseWheelUnit::Line,
          delta: egui::vec2(*dx, *dy),
          phase: egui::TouchPhase::Move,
          source: egui::MouseWheelSource::Wheel,
          modifiers: self.get_modifiers(),
        });

        true
      }
      _ => false,
    }
  }

  /// Builds one frame of `build`, laid out from the top (`DeveloperWorkArea`): menu bar in tools mode, drawer when
  /// open, then frame readout top left and camera readout bottom right, the HUD's crosshair centred and its readout
  /// above the camera readout, the notice beside the frame readout, the paused banner centred on the screen, panels
  /// between, the main menu centred over a game dimmed or over none outside tools mode, and a toast at the bottom
  /// while the drawer is closed. While loading, the loading view covers everything except the notice. With the drawer
  /// or tools mode on and no loading, left clicks on the view are kept for `take_view_click`.
  pub fn build(&mut self, build: DeveloperBuild<'_>) -> DeveloperFrame {
    let began: Instant = Instant::now();
    let DeveloperBuild {
      view,
      frame,
      camera,
      loading,
      panels: mut views,
      mut menu_bar,
      main_menu,
      notice,
      is_paused,
      mut overlay,
    } = build;
    // Tools mode hides the main menu, so the level it covers can be looked at; a load covers it as it covers all.
    let mut main_menu: Option<&mut DeveloperMainMenu> = main_menu.filter(|_| !self.is_tools && loading.is_none());
    let scale: f32 = view.get_scale();
    let mut input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(view.width as f32 / scale, view.height as f32 / scale),
      )),
      time: Some(self.started.elapsed().as_secs_f64()),
      events: std::mem::take(&mut self.events),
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

    // Gone in its time: the game builds the layer on a clock, input or none.
    if self.toast.as_ref().is_some_and(|toast| !toast.is_shown(Instant::now())) {
      self.toast = None;
    }

    let is_open: bool = self.is_open;
    let is_tools: bool = self.is_tools;
    // A click that closes a menu or a list is the popup's, not the view's: egui closes a popup on the click outside it
    // and hands the click on to what lies under it.
    let is_popup_open: bool = egui::Popup::is_any_open(&self.context);
    let console: &mut DeveloperConsole = &mut self.console;
    let panels: &mut DeveloperPanels = &mut self.panels;
    let image: Option<&egui::TextureHandle> = self.loading_picture.as_ref();
    let toast: Option<&DeveloperToast> = self.toast.as_ref();
    let mut view_click: Option<egui::Pos2> = None;
    let mut work_area: DeveloperWorkArea = DeveloperWorkArea::default();
    let output: egui::FullOutput = self.context.run_ui(input, |ui| {
      let height: f32 = ui.ctx().content_rect().height();
      let fill: egui::Color32 = egui::Color32::from_black_alpha(220);

      // Painted first, so the menu bar and the drawer show over it.
      if let Some(loading) = loading {
        Self::show_loading(ui, loading, image);
      }

      // The paused game dimmed under everything else, the readouts and the drawer included.
      if let Some(main_menu) = main_menu.as_deref() {
        DeveloperMainMenuView::dim(ui, main_menu);
      }

      // The menu bar is tools mode's own strip across the top; leaving tools mode closes a menu open in it, as egui
      // lets go of a popup not shown.
      work_area.menu_bar = is_tools.then(|| {
        egui::Panel::top("developer_menu_bar")
          .frame(egui::Frame::new().fill(fill).inner_margin(4.0))
          .show(ui, |ui| {
            if let Some(menu_bar) = menu_bar.as_deref_mut() {
              DeveloperMenuBarView::show(ui, menu_bar);
            }
          })
          .response
          .rect
      });
      // A drawer under the menu bar, full width, as X-Ray's, id Tech's and Unreal's consoles open, shown whole at once
      // at a fixed height: a panel sized from its content would shrink by its margin every frame. Closing it is the
      // console key's or Escape's.
      let mut suggestions: Option<egui::Rect> = None;

      work_area.drawer = is_open.then(|| {
        egui::Panel::top("developer_console")
          .exact_size(height * Self::CONSOLE_SHARE)
          .frame(egui::Frame::new().fill(fill).inner_margin(8.0))
          .show(ui, |ui| suggestions = console.show(ui))
          .response
          .rect
      });
      work_area.suggestions = suggestions;
      // What the menu bar and the drawer leave, the one work area everything below them takes.
      work_area.free = ui.available_rect_before_wrap();

      // Over the load's view too: whoever sits at the machine is told from the start.
      if loading.is_some() {
        work_area.notice = notice.map(|notice| Self::show_notice(ui, work_area.free, None, notice));

        return;
      }

      work_area.frame = Self::show_block(
        ui,
        "developer_frame",
        egui::Align2::LEFT_TOP,
        egui::vec2(8.0, work_area.free.top() + 8.0),
        frame,
      );
      work_area.camera = Self::show_block(
        ui,
        "developer_camera",
        egui::Align2::RIGHT_BOTTOM,
        egui::vec2(-8.0, -8.0),
        camera,
      );

      if let Some(overlay) = overlay.as_deref_mut() {
        overlay.show(
          ui,
          DeveloperOverlayRoom {
            camera: work_area.camera,
          },
        );
      }

      work_area.notice = notice.map(|notice| Self::show_notice(ui, work_area.free, work_area.frame, notice));
      work_area.pause = is_paused.then(|| Self::show_pause(ui));
      // The panels start under the lower of the frame readout and the notice, so they cover neither.
      let top: f32 = [work_area.frame, work_area.notice]
        .into_iter()
        .flatten()
        .map(|shown| shown.bottom())
        .fold(work_area.free.top(), f32::max);
      // A window too short for both readouts leaves the panels no height, never a work area turned upside down.
      let bottom: f32 = work_area
        .camera
        .map_or(work_area.free.bottom(), |camera| camera.top())
        .max(top);

      work_area.panels = egui::Rect::from_x_y_ranges(work_area.free.x_range(), top..=bottom);

      panels.show(ui.ctx(), work_area.panels, &mut views);

      if let Some(main_menu) = main_menu.as_deref_mut() {
        DeveloperMainMenuView::show(ui, main_menu);
      }

      // Kept only while the drawer is shut (`toast`), whose log shows every answer while it is open.
      if let Some(toast) = toast {
        Self::show_toast(ui, work_area.free, toast);
      }

      if (is_open || is_tools) && !is_popup_open {
        view_click = Self::find_view_click(ui, work_area.free);
      }
    });
    let ran: Instant = Instant::now();

    self.work_area = work_area;
    self.view_click = view_click
      .map(|at| DeveloperViewClick { x: at.x, y: at.y })
      .or(self.view_click);
    self.take_copy(&output.platform_output.commands);

    let pixels_per_point: f32 = output.pixels_per_point;
    let primitives: Vec<egui::ClippedPrimitive> = self.context.tessellate(output.shapes, pixels_per_point);
    let frame: DeveloperFrame = DeveloperFrame {
      textures: DeveloperPaint::create_textures(output.textures_delta),
      ui_overlay: DeveloperPaint::create_ui_overlay(primitives, pixels_per_point),
    };

    self.build_times = DeveloperBuildTimes {
      run: ran.saturating_duration_since(began),
      tessellation: ran.elapsed(),
    };

    frame
  }

  /// Paints `loading` over all of `ui`: an opaque backing, `image` fitted above centre when present, as X-Ray shows
  /// its level logo, then the title over a progress bar and the detail line.
  fn show_loading(ui: &egui::Ui, loading: &DeveloperLoading, image: Option<&egui::TextureHandle>) {
    let screen: egui::Rect = ui.ctx().content_rect();
    let painter: &egui::Painter = ui.painter();

    painter.rect_filled(screen, 0.0, egui::Color32::from_gray(10));

    // The text sits in the screen's lower part with an image, its middle without.
    let center: egui::Pos2 = match image {
      Some(image) => {
        let size: egui::Vec2 = image.resolution_vec2();
        let room: egui::Vec2 = egui::vec2(screen.width() * 0.8, screen.height() * 0.62);
        let scale: f32 = (room.x / size.x).min(room.y / size.y);
        let shown: egui::Rect = egui::Rect::from_center_size(
          egui::pos2(screen.center().x, screen.top() + screen.height() * 0.38),
          size * scale,
        );

        painter.image(
          image.id(),
          shown,
          egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
          egui::Color32::WHITE,
        );

        egui::pos2(screen.center().x, screen.top() + screen.height() * 0.8)
      }
      None => screen.center(),
    };
    let bar: egui::Rect = egui::Rect::from_center_size(center, egui::vec2(screen.width() * 0.4, 6.0));

    painter.text(
      center - egui::vec2(0.0, 24.0),
      egui::Align2::CENTER_BOTTOM,
      &loading.title,
      egui::FontId::proportional(28.0),
      egui::Color32::from_gray(225),
    );
    painter.rect_filled(bar, 3.0, egui::Color32::from_gray(45));
    painter.rect_filled(
      egui::Rect::from_min_size(
        bar.min,
        egui::vec2(bar.width() * loading.progress.clamp(0.0, 1.0), bar.height()),
      ),
      3.0,
      egui::Color32::from_gray(200),
    );
    painter.text(
      center + egui::vec2(0.0, 20.0),
      egui::Align2::CENTER_TOP,
      &loading.detail,
      egui::FontId::monospace(14.0),
      egui::Color32::from_gray(140),
    );
  }

  /// Maps Control with C, X or V to egui clipboard actions: copy and cut become egui events; paste is requested from
  /// the game, which reads the clipboard only then (`paste`). Copies are also recorded, so console rows are copied when
  /// no field had a selection.
  fn take_clipboard_key(&mut self, key: egui::Key) {
    match key {
      egui::Key::C => {
        self.events.push(egui::Event::Copy);
        self.is_copy_asked = true;
      }
      egui::Key::X => self.events.push(egui::Event::Cut),
      egui::Key::V => self.is_paste_asked = true,
      _ => {}
    }
  }

  /// Takes whether a paste was requested, for the game to read the clipboard and call `paste`.
  pub fn take_paste_asked(&mut self) -> bool {
    std::mem::take(&mut self.is_paste_asked)
  }

  /// Pastes `text` into the focused field on the next build.
  pub fn paste(&mut self, text: String) {
    self.events.push(egui::Event::Paste(text));
  }

  /// Takes the last build's clipboard text for the game to write: a field selection copied or cut, or the shown console
  /// rows (`DeveloperLog::format_shown`) when a copy had no selection.
  pub fn take_copied(&mut self) -> Option<String> {
    self.copied.take()
  }

  /// Takes the last left click on the view, for the game to pick there; `None` when every click hit the layer.
  pub fn take_view_click(&mut self) -> Option<DeveloperViewClick> {
    self.view_click.take()
  }

  /// Returns where a left click landed on `free`, the area the menu bar and drawer leave, using egui's hit test. The
  /// area is one widget beneath every window, readout and popup, so clicks on those never count.
  fn find_view_click(ui: &mut egui::Ui, free: egui::Rect) -> Option<egui::Pos2> {
    let response: egui::Response = ui.interact(free, egui::Id::unique("developer_view"), egui::Sense::click());

    response
      .clicked_by(egui::PointerButton::Primary)
      .then(|| response.interact_pointer_pos())
      .flatten()
  }

  /// Keeps the build's copied text from egui `commands`: the last copied text, else the shown console rows when a copy
  /// was requested.
  fn take_copy(&mut self, commands: &[egui::OutputCommand]) {
    let copied: Option<String> = commands.iter().rev().find_map(|command| match command {
      egui::OutputCommand::CopyText(text) => Some(text.clone()),
      _ => None,
    });
    let is_copy_asked: bool = std::mem::take(&mut self.is_copy_asked);

    if let Some(text) = copied {
      self.copied = Some(text);
    } else if is_copy_asked {
      // Nothing showing leaves the clipboard as it was.
      self.copied = Some(self.console.get_log().format_shown()).filter(|text| !text.is_empty());
    }
  }

  /// Returns the keyboard to the console line once the drawer closes, taking it from any panel field, which drops that
  /// field's typing.
  fn close_console_if_closed(&mut self) {
    if self.is_open {
      self.toast = None;
    } else {
      self.console.close();
      self.context.memory_mut(egui::Memory::stop_text_input);
    }
  }

  /// Tracks held modifiers; focus loss releases all, since their releases never arrive.
  fn follow_modifiers(&mut self, kind: &PlatformEventKind) {
    match kind {
      PlatformEventKind::Key { scancode, is_down, .. } if DeveloperKeys::get_modifier(*scancode).is_some() => {
        if *is_down {
          self.held.insert(*scancode);
        } else {
          self.held.remove(scancode);
        }
      }
      PlatformEventKind::Focused { is_focused: false } => self.held.clear(),
      _ => {}
    }
  }

  /// Returns the modifiers of the held keys.
  pub(crate) fn get_modifiers(&self) -> egui::Modifiers {
    self
      .held
      .iter()
      .filter_map(|scancode| DeveloperKeys::get_modifier(*scancode))
      .fold(egui::Modifiers::NONE, |modifiers, modifier| modifiers | modifier)
  }

  /// Draws `toast` centred at the bottom of `free` over the panels, monospace on a dark backing, failures in the error
  /// colour; clicks pass through.
  fn show_toast(ui: &mut egui::Ui, free: egui::Rect, toast: &DeveloperToast) {
    let color: egui::Color32 = if toast.is_failed {
      ui.visuals().error_fg_color
    } else {
      egui::Color32::from_gray(220)
    };

    egui::Area::new(egui::Id::unique("developer_toast"))
      .order(egui::Order::Foreground)
      .pivot(egui::Align2::CENTER_BOTTOM)
      .fixed_pos(egui::pos2(free.center().x, free.bottom() - 8.0))
      .interactable(false)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(220))
          .inner_margin(8.0)
          .corner_radius(3.0)
          .show(ui, |ui| {
            ui.add(egui::Label::new(egui::RichText::new(&toast.line).monospace().color(color)).extend());
          });
      });
  }

  /// Draws `notice` top right in `free`, wrapped to the width beside the `frame` readout, monospace in the warning
  /// colour on a dark backing, and returns its rect. It sits above floating panels so it is never hidden; clicks pass
  /// through.
  fn show_notice(ui: &mut egui::Ui, free: egui::Rect, frame: Option<egui::Rect>, notice: &str) -> egui::Rect {
    let left: f32 = frame.map_or(free.left(), |frame| frame.right()) + 8.0;
    // The whole notice's, its backing's margin within it.
    let width: f32 = (free.right() - 8.0 - left).max(0.0);
    let color: egui::Color32 = ui.visuals().warn_fg_color;

    egui::Area::new(egui::Id::unique("developer_notice"))
      .order(egui::Order::Foreground)
      .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-8.0, free.top() + 8.0))
      .interactable(false)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        ui.set_max_width(width);

        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(220))
          .inner_margin(6.0)
          .corner_radius(3.0)
          .show(ui, |ui| {
            ui.add(egui::Label::new(egui::RichText::new(notice).monospace().color(color)).wrap());
          });
      })
      .response
      .rect
  }

  /// Draws the paused banner centred on the screen, whatever its size and scale, monospace on a dark backing, and
  /// returns its rect. It sits above floating panels; clicks pass through.
  fn show_pause(ui: &mut egui::Ui) -> egui::Rect {
    egui::Area::new(egui::Id::unique("developer_pause"))
      .order(egui::Order::Foreground)
      .pivot(egui::Align2::CENTER_CENTER)
      .fixed_pos(ui.ctx().content_rect().center())
      .interactable(false)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(220))
          .inner_margin(egui::Margin::symmetric(12, 6))
          .corner_radius(3.0)
          .show(ui, |ui| {
            ui.add(
              egui::Label::new(
                egui::RichText::new(Self::PAUSED)
                  .monospace()
                  .strong()
                  .color(egui::Color32::from_gray(230)),
              )
              .extend(),
            );
          });
      })
      .response
      .rect
  }

  /// Draws `lines` on a dark backing anchored to a window corner by `anchor` with `offset`, returning the rect; nothing
  /// without lines.
  fn show_block(
    ui: &mut egui::Ui,
    name: &str,
    anchor: egui::Align2,
    offset: egui::Vec2,
    lines: &[String],
  ) -> Option<egui::Rect> {
    if lines.is_empty() {
      return None;
    }

    let shown: egui::InnerResponse<()> = egui::Area::new(egui::Id::unique(name))
      .anchor(anchor, offset)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(160))
          .inner_margin(6.0)
          .corner_radius(3.0)
          .show(ui, |ui| {
            for line in lines {
              ui.add(
                egui::Label::new(
                  egui::RichText::new(line)
                    .monospace()
                    .color(egui::Color32::from_gray(220)),
                )
                .extend(),
              );
            }
          });
      });

    Some(shown.response.rect)
  }
}
