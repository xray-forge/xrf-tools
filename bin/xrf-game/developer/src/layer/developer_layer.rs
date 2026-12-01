use std::collections::BTreeSet;
use std::time::Instant;

use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformScancode};

use crate::bar::developer_bar_view::DeveloperBarView;
use crate::console::developer_console::DeveloperConsole;
use crate::input::developer_keys::DeveloperKeys;
use crate::layer::developer_build::DeveloperBuild;
use crate::layer::developer_build_times::DeveloperBuildTimes;
use crate::layer::developer_frame::DeveloperFrame;
use crate::layer::developer_loading::DeveloperLoading;
use crate::layer::developer_picture::DeveloperPicture;
use crate::layer::developer_room::DeveloperRoom;
use crate::layer::developer_toast::DeveloperToast;
use crate::layer::developer_view::DeveloperView;
use crate::layer::developer_view_click::DeveloperViewClick;
use crate::paint::developer_paint::DeveloperPaint;
use crate::panel::developer_panels::DeveloperPanels;

/// The developer layer: an egui interface over the game, built on the main thread from the platform's events and sent
/// to the renderer's layer pass as meshes, egui's core alone through a first-party pass. It shows the frame's readout
/// in the top left corner and the camera's in the bottom right always, the panels the game lends it open
/// (`DeveloperPanels`), a notice the game gives standing in the top right corner while it gives one, the bar as a strip
/// across the top while tools mode is on, and the console as a drawer below it while open. While either is on it takes
/// the keyboard and the mouse, for the bar, the drawer and the panels alike, and keeps a left click on the view between
/// them for the game to pick by.
pub struct DeveloperLayer {
  context: egui::Context,
  /// Input egui has not been given yet, in the order it came.
  events: Vec<egui::Event>,
  /// The modifier keys held down.
  held: BTreeSet<PlatformScancode>,
  console: DeveloperConsole,
  panels: DeveloperPanels,
  is_open: bool,
  /// Whether tools mode is on, as the game holds it.
  is_tools: bool,
  /// Tools mode as its key or Escape asked it since the last take, for the game to set.
  tools_asked: Option<bool>,
  /// Whether the pause key asked the game's pause switched since the last take.
  is_pause_asked: bool,
  /// The last answer of a line the bar or a panel ran, shown for a while while the drawer is shut.
  toast: Option<DeveloperToast>,
  /// Where the last build laid its parts out.
  room: DeveloperRoom,
  started: Instant,
  /// The picture the loading view shows, let go once loading ends.
  loading_picture: Option<egui::TextureHandle>,
  /// Whether a copy, and a paste, was asked since the last build, and the last take.
  is_copy_asked: bool,
  is_paste_asked: bool,
  /// What the last build put on the clipboard, not yet taken.
  copied: Option<String>,
  /// The last left click on the view a build saw, not yet taken.
  view_click: Option<DeveloperViewClick>,
  /// What the last build took, by its parts.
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
      is_pause_asked: false,
      toast: None,
      room: DeveloperRoom::default(),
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
  /// The share of the window's height the console's drawer opens to.
  const CONSOLE_SHARE: f32 = 0.4;

  /// What the last build took: egui's run, then the tessellation and painting into the layer; zero before the first.
  pub fn get_build_times(&self) -> DeveloperBuildTimes {
    self.build_times
  }

  /// Whether the console is open.
  pub fn is_open(&self) -> bool {
    self.is_open
  }

  /// Whether tools mode is on, as the game last set it.
  pub fn is_tools(&self) -> bool {
    self.is_tools
  }

  /// Whether the layer holds the keyboard and the mouse: while the drawer is open or tools mode is on.
  pub fn is_holding(&self) -> bool {
    self.is_open || self.is_tools
  }

  /// Sets tools mode as the game holds it; turned off with the drawer shut, any panel field lets the keyboard go.
  pub fn set_tools(&mut self, is_tools: bool) {
    self.is_tools = is_tools;

    if !self.is_holding() {
      self.context.memory_mut(egui::Memory::stop_text_input);
    }
  }

  /// What tools mode its key or Escape asked since the last take, for the game to set as `tools on|off` sets it.
  pub fn take_tools_asked(&mut self) -> Option<bool> {
    self.tools_asked.take()
  }

  /// Whether the pause key asked since the last take that the game's pause be switched, as `pause` switches it.
  pub fn take_pause_asked(&mut self) -> bool {
    std::mem::take(&mut self.is_pause_asked)
  }

  /// Shows `toast` from the next build for its time, replacing any shown; none while the drawer is open, whose log shows
  /// the answer.
  pub fn toast(&mut self, toast: DeveloperToast) {
    if !self.is_open {
      self.toast = Some(toast);
    }
  }

  /// Where the last build laid its parts out.
  pub fn get_room(&self) -> DeveloperRoom {
    self.room
  }

  pub fn get_console_mut(&mut self) -> &mut DeveloperConsole {
    &mut self.console
  }

  /// Its panels' windows: where each stands, and which a close button shut.
  pub fn get_panels_mut(&mut self) -> &mut DeveloperPanels {
    &mut self.panels
  }

  /// Shows `picture` behind the loading view while it is drawn; it is let go once a frame is built without one.
  pub fn set_loading_picture(&mut self, picture: &DeveloperPicture) {
    let size: [usize; 2] = [picture.width as usize, picture.height as usize];
    let image: egui::ColorImage = egui::ColorImage::from_rgba_unmultiplied(size, &picture.rgba);

    self.loading_picture = Some(self.context.load_texture(
      "developer_loading_picture",
      image,
      egui::TextureOptions::LINEAR,
    ));
  }

  /// Takes a platform event in `view`, answering whether the layer kept it from the game: the console, tools and pause
  /// keys always, and keys, text and the mouse while the drawer is open or tools mode is on, so none reaches the game
  /// then; Escape shuts the drawer, else asks tools mode off, else is passed on for the game to pause by. Modifier keys
  /// are followed either way, so one held as the console opens still counts.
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
        } else {
          self.tools_asked = Some(false);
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

  /// Builds one frame of `build`, laid out from the top (`DeveloperRoom`): the bar's strip while tools mode is on, the
  /// drawer under it while open, then in the room left the frame lines in its top left corner and the camera lines in
  /// the window's bottom right, as xrf-app lays its viewport's readouts out, the notice in the room's top right beside
  /// the frame lines, the panels lent, each a window, under both and over the camera lines, and the last toast at the
  /// room's bottom while the drawer is shut; or, while the level loads, the load's view over the whole window in their
  /// place, the notice over it. While the drawer is open or tools mode is on and no load shows, a left click on the
  /// view is kept for `take_view_click`.
  pub fn build(&mut self, build: DeveloperBuild<'_>) -> DeveloperFrame {
    let began: Instant = Instant::now();
    let DeveloperBuild {
      view,
      frame,
      camera,
      loading,
      panels: mut views,
      mut bar,
      notice,
    } = build;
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

    // The picture is the loading view's alone: let go with it, its texture freed.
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
    let picture: Option<&egui::TextureHandle> = self.loading_picture.as_ref();
    let toast: Option<&DeveloperToast> = self.toast.as_ref();
    let mut view_click: Option<egui::Pos2> = None;
    let mut room: DeveloperRoom = DeveloperRoom::default();
    let output: egui::FullOutput = self.context.run_ui(input, |ui| {
      let height: f32 = ui.ctx().content_rect().height();
      let fill: egui::Color32 = egui::Color32::from_black_alpha(220);

      // Painted first, so the bar and the drawer show over it.
      if let Some(loading) = loading {
        Self::show_loading(ui, loading, picture);
      }

      // The bar is tools mode's own strip across the top; leaving tools mode closes a menu open in it, as egui lets go
      // of a popup not shown.
      room.bar = is_tools.then(|| {
        egui::Panel::top("developer_bar")
          .frame(egui::Frame::new().fill(fill).inner_margin(4.0))
          .show(ui, |ui| {
            if let Some(bar) = bar.as_deref_mut() {
              DeveloperBarView::show(ui, bar);
            }
          })
          .response
          .rect
      });
      // A drawer under the bar, full width, as X-Ray's, id Tech's and Unreal's consoles open, shown whole at once at a
      // fixed height: a panel sized from its content would shrink by its margin every frame. Closing it is the console
      // key's or Escape's.
      let mut suggestions: Option<egui::Rect> = None;

      room.drawer = is_open.then(|| {
        egui::Panel::top("developer_console")
          .exact_size(height * Self::CONSOLE_SHARE)
          .frame(egui::Frame::new().fill(fill).inner_margin(8.0))
          .show(ui, |ui| suggestions = console.show(ui))
          .response
          .rect
      });
      room.suggestions = suggestions;
      // What the bar and the drawer leave, the one room everything below them takes.
      room.free = ui.available_rect_before_wrap();

      // Over the load's view too: whoever sits at the machine is told from the start.
      if loading.is_some() {
        room.notice = notice.map(|notice| Self::show_notice(ui, room.free, None, notice));

        return;
      }

      room.frame = Self::show_block(
        ui,
        "developer_frame",
        egui::Align2::LEFT_TOP,
        egui::vec2(8.0, room.free.top() + 8.0),
        frame,
      );
      room.camera = Self::show_block(
        ui,
        "developer_camera",
        egui::Align2::RIGHT_BOTTOM,
        egui::vec2(-8.0, -8.0),
        camera,
      );
      room.notice = notice.map(|notice| Self::show_notice(ui, room.free, room.frame, notice));
      // The panels start under the lower of the frame readout and the notice, so they cover neither.
      let top: f32 = [room.frame, room.notice]
        .into_iter()
        .flatten()
        .map(|shown| shown.bottom())
        .fold(room.free.top(), f32::max);
      // A window too short for both readouts leaves the panels no height, never a room turned upside down.
      let bottom: f32 = room.camera.map_or(room.free.bottom(), |camera| camera.top()).max(top);

      room.panels = egui::Rect::from_x_y_ranges(room.free.x_range(), top..=bottom);

      panels.show(ui.ctx(), room.panels, &mut views);

      // Kept only while the drawer is shut (`toast`), whose log shows every answer while it is open.
      if let Some(toast) = toast {
        Self::show_toast(ui, room.free, toast);
      }

      if (is_open || is_tools) && !is_popup_open {
        view_click = Self::find_view_click(ui, room.free);
      }
    });
    let ran: Instant = Instant::now();

    self.room = room;
    self.view_click = view_click
      .map(|at| DeveloperViewClick { x: at.x, y: at.y })
      .or(self.view_click);
    self.take_copy(&output.platform_output.commands);

    let pixels_per_point: f32 = output.pixels_per_point;
    let primitives: Vec<egui::ClippedPrimitive> = self.context.tessellate(output.shapes, pixels_per_point);
    let frame: DeveloperFrame = DeveloperFrame {
      textures: DeveloperPaint::create_textures(output.textures_delta),
      layer: DeveloperPaint::create_layer(primitives, pixels_per_point),
    };

    self.build_times = DeveloperBuildTimes {
      run: ran.saturating_duration_since(began),
      tessellation: ran.elapsed(),
    };

    frame
  }

  /// Paints `loading` over the whole of `ui`: an opaque backing, `picture` fitted whole above the middle where there is
  /// one, as X-Ray's loading screen shows its level logo, and under it the title over a bar filled to its progress and
  /// the detail.
  fn show_loading(ui: &egui::Ui, loading: &DeveloperLoading, picture: Option<&egui::TextureHandle>) {
    let screen: egui::Rect = ui.ctx().content_rect();
    let painter: &egui::Painter = ui.painter();

    painter.rect_filled(screen, 0.0, egui::Color32::from_gray(10));

    // The text sits in the screen's lower part with a picture, its middle without.
    let center: egui::Pos2 = match picture {
      Some(picture) => {
        let size: egui::Vec2 = picture.size_vec2();
        let room: egui::Vec2 = egui::vec2(screen.width() * 0.8, screen.height() * 0.62);
        let scale: f32 = (room.x / size.x).min(room.y / size.y);
        let shown: egui::Rect = egui::Rect::from_center_size(
          egui::pos2(screen.center().x, screen.top() + screen.height() * 0.38),
          size * scale,
        );

        painter.image(
          picture.id(),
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

  /// Turns Control with C, X or V into what egui's fields copy, cut and paste by, as an integration of egui does: a
  /// copy and a cut are egui's events; a paste is asked of the game, which reads the clipboard only then (`paste`). A
  /// copy is noted too, so the console's rows are copied where no field had a selection to copy.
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

  /// Whether a paste was asked since the last take, for the game to read the clipboard and hand its text to `paste`.
  pub fn take_paste_asked(&mut self) -> bool {
    std::mem::take(&mut self.is_paste_asked)
  }

  /// Pastes `text` into the field that has the keyboard, at the next build.
  pub fn paste(&mut self, text: String) {
    self.events.push(egui::Event::Paste(text));
  }

  /// What the last build put on the clipboard, for the game to write: a field's selection copied or cut, or, where a
  /// copy was asked and no field copied, the console's rows that show (`DeveloperLog::format_shown`).
  pub fn take_copied(&mut self) -> Option<String> {
    self.copied.take()
  }

  /// The last left click on the view since the last take, for the game to pick what is drawn there; none where every
  /// click since landed on the layer.
  pub fn take_view_click(&mut self) -> Option<DeveloperViewClick> {
    self.view_click.take()
  }

  /// Where a left click landed on `free`, the room the bar and the drawer leave: the view, as egui tells it from the
  /// layer by its own hit test. The room is one widget under every window, readout and popup, so a click on any of
  /// those is theirs, never the view's.
  fn find_view_click(ui: &mut egui::Ui, free: egui::Rect) -> Option<egui::Pos2> {
    let response: egui::Response = ui.interact(free, egui::Id::unique("developer_view"), egui::Sense::click());

    response
      .clicked_by(egui::PointerButton::Primary)
      .then(|| response.interact_pointer_pos())
      .flatten()
  }

  /// Keeps what a build copied, from egui's `commands`: the last text a field or a selection copied, else, where a copy
  /// was asked, the console's rows that show, made only then.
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

  /// Leaves the console's keyboard with its line once the drawer is shut, taken from any panel's field that had it,
  /// which lets go of what was typed there; opened, the drawer's log shows what a toast would.
  fn close_console_if_closed(&mut self) {
    if self.is_open {
      self.toast = None;
    } else {
      self.console.close();
      self.context.memory_mut(egui::Memory::stop_text_input);
    }
  }

  /// Follows which modifier keys are held; losing focus lets all go, since their releases will never arrive.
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

  /// The modifiers the held keys make.
  pub(crate) fn get_modifiers(&self) -> egui::Modifiers {
    self
      .held
      .iter()
      .filter_map(|scancode| DeveloperKeys::get_modifier(*scancode))
      .fold(egui::Modifiers::NONE, |modifiers, modifier| modifiers | modifier)
  }

  /// `toast` at the middle of the bottom of `free`, over the panels, in monospace on a dark backing, a failure in the
  /// style's error colour; clicks pass through it to what lies under.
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

  /// `notice` in the top right corner of `free`, wrapped to the width `frame`, the frame readout where it shows, leaves
  /// beside it, in monospace in the style's warning colour on a dark backing, and where it stands. It shows over a
  /// floating panel, so it is never hidden while it holds, and clicks pass through it to what lies under.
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

  /// A block of `lines` held to a corner of the window by `anchor`, `offset` in from it, over a dark backing, and where
  /// it stands; none without lines.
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
