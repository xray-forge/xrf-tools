use crate::panel::audio::developer_audio::DeveloperAudio;
use crate::panel::audio::developer_audio_ask::DeveloperAudioAsk;
use crate::panel::developer_answer_age::DeveloperAnswerAge;
use crate::panel::developer_combo::DeveloperCombo;
use crate::panel::developer_combo_empty::DeveloperComboEmpty;
use crate::panel::developer_combo_pick::DeveloperComboPick;
use crate::panel::developer_drag::DeveloperDrag;
use crate::panel::developer_dragged::DeveloperDragged;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_section::DeveloperSection;
use crate::panel::table::developer_table_view::DeveloperTableView;

/// The audio panel: the volumes to drag, then how fresh its read is and why nothing, or only the world's side, shows,
/// then in sections a header opens or shuts, whether the level is heard and the voices it plays open at first, the
/// music and the ambient's channels, the mixer with what it refused and the gains it plays at, and the acoustics. It
/// draws a `DeveloperAudio` the game fills and holds only the volume being dragged or typed.
#[derive(Debug, Default)]
pub struct DeveloperAudioPanel {
  audio: DeveloperAudio,
  /// The volume dragged or typed in the last build, none otherwise, so it shows the settings' between.
  dragged: Option<DeveloperDragged>,
}

impl DeveloperAudioPanel {
  /// From silent to full, as the settings hold a volume.
  const VOLUME_RANGE: std::ops::RangeInclusive<f32> = 0.0..=1.0;

  /// A hundredth of the range for every two points dragged.
  const VOLUME_SPEED: f64 = 0.005;

  /// The track list's empty choice: the level's schedule picks, as the console's `set_music auto`.
  const AUTO: &'static str = "auto";

  /// What the panel shows, for the game to fill.
  pub fn get_audio_mut(&mut self) -> &mut DeveloperAudio {
    &mut self.audio
  }

  /// Each volume as a drag value from silent to full under its name, its value asked once let go, as the settings take
  /// it.
  fn show_volumes(
    &mut self,
    ui: &mut egui::Ui,
    dragged: Option<&DeveloperDragged>,
    asked: &mut Vec<DeveloperAudioAsk>,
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
          asked.push(DeveloperAudioAsk::Volume {
            name: volume.name.clone(),
            value,
          });
        }
      });
    }
  }

  /// `lines` a label each, as wide as each is.
  fn show_lines(ui: &mut egui::Ui, lines: &[String]) {
    for line in lines {
      ui.add(egui::Label::new(line.as_str()).extend());
    }
  }

  /// `lines` a label each in `color`, wrapped at `width`, so a long reason never sets the panel's width.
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

  /// The width the short lines and the tables need in the monospace font, which the long lines wrap at.
  fn measure_width(ui: &egui::Ui, audio: &DeveloperAudio) -> f32 {
    let font: egui::FontId = egui::TextStyle::Monospace.resolve(ui.style());
    let glyph: f32 = ui.ctx().fonts_mut(|fonts| fonts.glyph_width(&font, ' '));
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

    glyph * widest as f32
  }

  /// What the game's read of the level's sound shows, under the volumes, answering the track picked where one was.
  fn show_read(&self, ui: &mut egui::Ui) -> Option<DeveloperAudioAsk> {
    let audio: &DeveloperAudio = &self.audio;
    let weak: egui::Color32 = ui.visuals().weak_text_color();
    let mut picked: Option<DeveloperAudioAsk> = None;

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

      if audio.refused.is_empty() {
        ui.label(egui::RichText::new("Nothing refused").color(weak));
      } else {
        Self::show_wrapped(ui, &audio.refused, text, width);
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

  /// The level's tracks in a list, the one picked by hand shown, else "auto", the schedule's own pick, offered first;
  /// drawn disabled under the reason where none can be picked now. Answers what was clicked.
  fn show_track(ui: &mut egui::Ui, audio: &DeveloperAudio) -> Option<DeveloperAudioAsk> {
    if let Some(reason) = &audio.music_unavailable {
      ui.label(egui::RichText::new(reason).color(ui.visuals().weak_text_color()));
    }

    let font: egui::FontId = egui::TextStyle::Monospace.resolve(ui.style());
    let glyph: f32 = ui.ctx().fonts_mut(|fonts| fonts.glyph_width(&font, ' '));
    let longest: usize = audio
      .tracks
      .iter()
      .map(|track| track.chars().count())
      .chain([Self::AUTO.len()])
      .max()
      .unwrap_or(0);
    // As wide as its longest name and the list's arrow, so no name is cut.
    let width: f32 = glyph * longest as f32 + ui.spacing().icon_width + ui.spacing().button_padding.x * 2.0;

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
          DeveloperAudioAsk::Track(match pick {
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
    let mut asked: Vec<DeveloperAudioAsk> = Vec::new();

    DeveloperSection::show(ui, "Volumes", true, |ui| {
      self.show_volumes(ui, dragged.as_ref(), &mut asked);
    });

    asked.extend(self.show_read(ui));

    for ask in asked {
      self.audio.ask(ask);
    }
  }
}
