use crate::panel::audio::developer_audio::DeveloperAudio;
use crate::panel::developer_answer_age::DeveloperAnswerAge;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_section::DeveloperSection;
use crate::panel::table::developer_table_view::DeveloperTableView;

/// The audio panel: how fresh its read is and why nothing, or only the world's side, shows, then in sections a header
/// opens or shuts, whether the level is heard and the voices it plays open at first, the music and the ambient's
/// channels, the mixer with what it refused, and the acoustics. It draws a `DeveloperAudio` the game fills and holds
/// nothing of its own.
#[derive(Debug, Default)]
pub struct DeveloperAudioPanel {
  audio: DeveloperAudio,
}

impl DeveloperAudioPanel {
  /// What the panel shows, for the game to fill.
  pub fn get_audio_mut(&mut self) -> &mut DeveloperAudio {
    &mut self.audio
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
}

impl DeveloperPanel for DeveloperAudioPanel {
  fn get_kind(&self) -> DeveloperPanelKind {
    DeveloperPanelKind::Audio
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    let audio: &DeveloperAudio = &self.audio;
    let weak: egui::Color32 = ui.visuals().weak_text_color();

    if let Some(answer) = audio.answer.map(DeveloperAnswerAge::describe) {
      ui.label(egui::RichText::new(answer).color(weak));
    }

    // Short and the panel's only line then, so it sets the width as a title would.
    if let Some(absent) = &audio.absent {
      ui.add(egui::Label::new(egui::RichText::new(absent).color(ui.visuals().warn_fg_color)).extend());

      return;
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
  }
}
