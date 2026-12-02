use crate::panel::audio::developer_audio::DeveloperAudio;
use crate::panel::audio::developer_audio_request::DeveloperAudioRequest;
use crate::panel::developer_answer_age::DeveloperAnswerAge;
use crate::panel::developer_combo::DeveloperCombo;
use crate::panel::developer_combo_empty::DeveloperComboEmpty;
use crate::panel::developer_combo_pick::DeveloperComboPick;
use crate::panel::developer_drag::DeveloperDrag;
use crate::panel::developer_dragged::DeveloperDragged;
use crate::panel::developer_monospace::DeveloperMonospace;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_section::DeveloperSection;
use crate::panel::table::developer_table_view::DeveloperTableView;

/// Audio panel: draggable volumes, read freshness and absence reasons, then collapsible sections for listener and
/// voices (open initially), music and ambient channels, mixer with refusals and gains, and acoustics. It draws a
/// game-filled `DeveloperAudio` and holds only the volume being edited.
#[derive(Debug, Default)]
pub struct DeveloperAudioPanel {
  audio: DeveloperAudio,
  /// Volume being dragged or typed in the last build, so it shows instead of the settings value.
  dragged: Option<DeveloperDragged>,
}

impl DeveloperAudioPanel {
  /// Volume range from silent to full.
  const VOLUME_RANGE: std::ops::RangeInclusive<f32> = 0.0..=1.0;

  /// Drag speed: a hundredth of the range per two points.
  const VOLUME_SPEED: f64 = 0.005;

  /// Track list choice returning to the level schedule, as `set_music auto` does.
  const AUTO: &'static str = "auto";

  /// Returns the panel data for the game to fill.
  pub fn get_audio_mut(&mut self) -> &mut DeveloperAudio {
    &mut self.audio
  }

  /// Draws each volume as a drag value under its name, requesting the value on release.
  fn show_volumes(
    &mut self,
    ui: &mut egui::Ui,
    dragged: Option<&DeveloperDragged>,
    asked: &mut Vec<DeveloperAudioRequest>,
  ) {
    // The names in one column, as wide as the longest.
    let width: usize = self
      .audio
      .volumes
      .iter()
      .map(|volume| volume.name.chars().count())
      .max()
      .unwrap_or(0);

    for volume in &self.audio.volumes {
      ui.horizontal(|ui| {
        ui.label(format!("{:<width$}", volume.name));

        let drag: DeveloperDrag<'_> = DeveloperDrag {
          key: &volume.name,
          value: volume.value,
          range: Self::VOLUME_RANGE,
          speed: Self::VOLUME_SPEED,
        };

        if let Some(value) = drag.show(ui, dragged, &mut self.dragged) {
          asked.push(DeveloperAudioRequest::Volume {
            name: volume.name.clone(),
            value,
          });
        }
      });
    }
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
  fn measure_width(ui: &egui::Ui, audio: &DeveloperAudio) -> f32 {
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

    DeveloperMonospace::measure(ui, widest)
  }

  /// Draws the game's sound read under the volumes, returning a picked track request, if any.
  fn show_read(&self, ui: &mut egui::Ui) -> Option<DeveloperAudioRequest> {
    let audio: &DeveloperAudio = &self.audio;
    let weak: egui::Color32 = ui.visuals().weak_text_color();
    let mut picked: Option<DeveloperAudioRequest> = None;

    if let Some(answer) = audio.answer.map(DeveloperAnswerAge::describe) {
      ui.label(egui::RichText::new(answer).color(weak));
    }

    // Short, and the only line under the volumes then, so it never sets the width alone; the track's list still shows,
    // drawn disabled under why.
    if let Some(absent) = &audio.absent {
      ui.add(egui::Label::new(egui::RichText::new(absent).color(ui.visuals().warn_fg_color)).extend());
      DeveloperSection::show(ui, "Music and ambient", false, |ui| {
        picked = Self::show_track(ui, audio);
      });

      return picked;
    }

    let width: f32 = Self::measure_width(ui, audio);
    let text: egui::Color32 = ui.visuals().text_color();

    Self::show_wrapped(ui, audio.unheard.as_slice(), ui.visuals().warn_fg_color, width);

    DeveloperSection::show(ui, "Listener", true, |ui| Self::show_lines(ui, &audio.listener));
    DeveloperSection::show(ui, "Voices", true, |ui| {
      DeveloperTableView::show(ui, &audio.voices, "No voice plays");

      if let Some(unlisted) = &audio.unlisted {
        ui.label(egui::RichText::new(unlisted).color(weak));
      }
    });
    DeveloperSection::show(ui, "Music and ambient", false, |ui| {
      picked = Self::show_track(ui, audio);
      Self::show_lines(ui, &audio.music);
      DeveloperTableView::show(ui, &audio.channels, "No channel plays");
    });
    DeveloperSection::show(ui, "Mixer", false, |ui| {
      Self::show_lines(ui, &audio.mixer);

      if audio.findings.is_empty() {
        ui.label(egui::RichText::new("Nothing refused").color(weak));
      } else {
        Self::show_wrapped(ui, &audio.findings, text, width);
      }
    });
    DeveloperSection::show(ui, "Acoustics", false, |ui| {
      if audio.acoustics.is_empty() {
        ui.label(egui::RichText::new("Not reported: the audio has not taken the scene").color(weak));
      } else {
        Self::show_wrapped(ui, &audio.acoustics, text, width);
      }
    });

    picked
  }

  /// Draws the track list showing the manual pick, else "auto", which is offered first; disabled under the reason when
  /// picking is unavailable. Returns the clicked request.
  fn show_track(ui: &mut egui::Ui, audio: &DeveloperAudio) -> Option<DeveloperAudioRequest> {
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
      DeveloperMonospace::measure(ui, longest) + ui.spacing().icon_width + ui.spacing().button_padding.x * 2.0;

    ui.add_enabled_ui(audio.music_unavailable.is_none(), |ui| {
      ui.horizontal(|ui| {
        ui.label("track");

        let list: DeveloperCombo<'_> = DeveloperCombo {
          key: "developer_audio_track",
          names: &audio.tracks,
          picked: audio.chosen.as_ref(),
          empty: DeveloperComboEmpty::Offered(Self::AUTO),
          width,
        };

        list.show(ui).map(|pick| {
          DeveloperAudioRequest::Track(match pick {
            DeveloperComboPick::Name(name) => Some(name),
            DeveloperComboPick::Empty => None,
          })
        })
      })
      .inner
    })
    .inner
  }
}

impl DeveloperPanel for DeveloperAudioPanel {
  fn get_kind(&self) -> DeveloperPanelKind {
    DeveloperPanelKind::Audio
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    // Kept only by the drag value held in this build.
    let dragged: Option<DeveloperDragged> = self.dragged.take();
    let mut asked: Vec<DeveloperAudioRequest> = Vec::new();

    DeveloperSection::show(ui, "Volumes", true, |ui| {
      self.show_volumes(ui, dragged.as_ref(), &mut asked);
    });

    asked.extend(self.show_read(ui));

    for ask in asked {
      self.audio.ask(ask);
    }
  }
}
