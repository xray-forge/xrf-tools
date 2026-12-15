use crate::panel::audio::devtools_audio::DevtoolsAudio;
use crate::panel::audio::devtools_audio_request::DevtoolsAudioRequest;
use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::devtools_combo::DevtoolsCombo;
use crate::panel::devtools_combo_empty::DevtoolsComboEmpty;
use crate::panel::devtools_combo_pick::DevtoolsComboPick;
use crate::panel::devtools_dragged::DevtoolsDragged;
use crate::panel::devtools_monospace::DevtoolsMonospace;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_section::DevtoolsSection;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;
use crate::panel::settings::devtools_setting_rows::DevtoolsSettingRows;
use crate::panel::table::devtools_table_view::DevtoolsTableView;

/// Audio panel: the audio settings as settings rows, read freshness and absence reasons, then collapsible sections for
/// listener and voices (open initially), music and ambient channels, mixer with refusals and gains, and acoustics. It
/// draws a game-filled `DevtoolsAudio` and holds only the setting being typed or dragged.
#[derive(Debug, Default)]
pub struct DevtoolsAudioPanel {
  audio: DevtoolsAudio,
  settings: DevtoolsSettingRows,
}

impl DevtoolsAudioPanel {
  /// Key of the settings rows.
  const SETTINGS_ID: &'static str = "devtools_audio";

  /// Track list choice returning to the level schedule, as `music set auto` does.
  const AUTO: &'static str = "auto";

  /// Returns the panel data for the game to fill.
  pub fn get_audio_mut(&mut self) -> &mut DevtoolsAudio {
    &mut self.audio
  }

  /// Draws the audio settings as rows, `dragged` being the value the last build dragged, asking each value set.
  fn show_settings(
    &mut self,
    ui: &mut egui::Ui,
    dragged: Option<&DevtoolsDragged>,
    asked: &mut Vec<DevtoolsAudioRequest>,
  ) {
    let changes: Vec<DevtoolsSettingChange> = self.settings.show(ui, Self::SETTINGS_ID, &self.audio.settings, dragged);

    asked.extend(
      changes
        .into_iter()
        .map(|DevtoolsSettingChange { path, value }| DevtoolsAudioRequest::Setting { path, value }),
    );
  }

  /// Draws one unwrapped label per line.
  fn show_lines(ui: &mut egui::Ui, lines: &[String]) {
    for line in lines {
      ui.add(egui::Label::new(line.as_str()).extend());
    }
  }

  /// Draws one label per line in `color`, wrapped at `width`, so long reasons never widen the panel.
  fn show_wrapped(ui: &mut egui::Ui, lines: &[String], color: egui::Color32, width: f32) {
    let font: egui::FontId = egui::TextStyle::Monospace.resolve(ui.style());

    for line in lines {
      // Laid out at the width here, as a wrapping label takes all the width a window sized to its content offers.
      let galley = ui
        .ctx()
        .fonts_mut(|fonts| fonts.layout(line.clone(), font.clone(), color, width));

      ui.add(egui::Label::new(galley));
    }
  }

  /// Measures the monospace width of short lines and tables, where long lines wrap.
  fn measure_width(ui: &egui::Ui, audio: &DevtoolsAudio) -> f32 {
    let widest: usize = audio
      .listener
      .iter()
      .chain(&audio.music)
      .chain(&audio.mixer)
      .cloned()
      .chain(audio.voices.format_lines())
      .chain(audio.channels.format_lines())
      .map(|line| line.chars().count())
      .max()
      .unwrap_or(0);

    DevtoolsMonospace::measure(ui, widest)
  }

  /// Draws the game's sound read under the settings, returning a picked track request, if any.
  fn show_read(&self, ui: &mut egui::Ui) -> Option<DevtoolsAudioRequest> {
    let audio: &DevtoolsAudio = &self.audio;
    let weak: egui::Color32 = ui.visuals().weak_text_color();
    let mut picked: Option<DevtoolsAudioRequest> = None;

    if let Some(answer) = audio.answer.map(DevtoolsAnswerAge::describe) {
      ui.label(egui::RichText::new(answer).color(weak));
    }

    // Short, and the only line under the settings then, so it never sets the width alone; the track's list still shows,
    // drawn disabled under why.
    if let Some(absent) = &audio.absent {
      ui.add(egui::Label::new(egui::RichText::new(absent).color(ui.visuals().warn_fg_color)).extend());
      DevtoolsSection::show(ui, "Music and ambient", false, |ui| {
        picked = Self::show_track(ui, audio);
      });

      return picked;
    }

    let width: f32 = Self::measure_width(ui, audio);
    let text: egui::Color32 = ui.visuals().text_color();

    Self::show_wrapped(ui, audio.unheard.as_slice(), ui.visuals().warn_fg_color, width);

    DevtoolsSection::show(ui, "Listener", true, |ui| Self::show_lines(ui, &audio.listener));
    DevtoolsSection::show(ui, "Voices", true, |ui| {
      DevtoolsTableView::show(ui, &audio.voices, "No voice plays");

      if let Some(unlisted) = &audio.unlisted {
        ui.label(egui::RichText::new(unlisted).color(weak));
      }
    });
    DevtoolsSection::show(ui, "Music and ambient", false, |ui| {
      picked = Self::show_track(ui, audio);
      Self::show_lines(ui, &audio.music);
      DevtoolsTableView::show(ui, &audio.channels, "No channel plays");
    });
    DevtoolsSection::show(ui, "Mixer", false, |ui| {
      Self::show_lines(ui, &audio.mixer);

      if audio.findings.is_empty() {
        ui.label(egui::RichText::new("Nothing refused").color(weak));
      } else {
        Self::show_wrapped(ui, &audio.findings, text, width);
      }
    });
    DevtoolsSection::show(ui, "Acoustics", false, |ui| {
      if audio.acoustics.is_empty() {
        ui.label(egui::RichText::new("Not reported: the audio has not taken the scene").color(weak));
      } else {
        Self::show_wrapped(ui, &audio.acoustics, text, width);
      }
    });

    picked
  }

  /// Draws the track list showing the manual pick, else "auto", which is offered first; disabled under the reason when
  /// picking is unavailable, and above why the last pick was refused. Returns the clicked request.
  fn show_track(ui: &mut egui::Ui, audio: &DevtoolsAudio) -> Option<DevtoolsAudioRequest> {
    if let Some(reason) = &audio.music_unavailable {
      ui.label(egui::RichText::new(reason).color(ui.visuals().weak_text_color()));
    }

    let longest: usize = audio
      .tracks
      .iter()
      .map(|track| track.chars().count())
      .chain([Self::AUTO.len()])
      .max()
      .unwrap_or(0);
    // As wide as its longest name and the list's arrow, so no name is cut.
    let width: f32 =
      DevtoolsMonospace::measure(ui, longest) + ui.spacing().icon_width + ui.spacing().button_padding.x * 2.0;

    let picked: Option<DevtoolsAudioRequest> = ui
      .add_enabled_ui(audio.music_unavailable.is_none(), |ui| {
        ui.horizontal(|ui| {
          ui.label("track");

          let list: DevtoolsCombo<'_> = DevtoolsCombo {
            key: "devtools_audio_track",
            names: &audio.tracks,
            picked: audio.chosen.as_ref(),
            empty: DevtoolsComboEmpty::Offered(Self::AUTO),
            width,
          };

          list.show(ui).map(|pick| {
            DevtoolsAudioRequest::Track(match pick {
              DevtoolsComboPick::Name(name) => Some(name),
              DevtoolsComboPick::Empty => None,
            })
          })
        })
        .inner
      })
      .inner;

    if let Some(refusal) = &audio.music_refusal {
      ui.label(egui::RichText::new(refusal).color(ui.visuals().error_fg_color));
    }

    picked
  }
}

impl DevtoolsPanel for DevtoolsAudioPanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    DevtoolsPanelKind::Audio
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    let dragged: Option<DevtoolsDragged> = self.settings.take_dragged();
    let mut asked: Vec<DevtoolsAudioRequest> = Vec::new();

    DevtoolsSection::show(ui, "Settings", true, |ui| {
      self.show_settings(ui, dragged.as_ref(), &mut asked);
    });

    asked.extend(self.show_read(ui));

    for ask in asked {
      self.audio.ask(ask);
    }
  }
}
