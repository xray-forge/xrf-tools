use std::time::Duration;

use xrf_setting_schema::{SettingField, SettingKind, SettingNumber, SettingValue};

use crate::panel::alife::devtools_alife::DevtoolsAlife;
use crate::panel::alife::devtools_alife_panel::DevtoolsAlifePanel;
use crate::panel::audio::devtools_audio::DevtoolsAudio;
use crate::panel::audio::devtools_audio_panel::DevtoolsAudioPanel;
use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panels::DevtoolsPanels;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_reference::DevtoolsSettingReference;
use crate::panel::table::devtools_table::DevtoolsTable;
use crate::panel::table::devtools_table_column::DevtoolsTableColumn;

/// 4K window at scale 1.5, in points.
pub(super) const SCREEN: egui::Vec2 = egui::vec2(2560.0, 1440.0);

/// Panel area: under the menu bar, above the camera readout.
pub(super) const FREE: egui::Rect = egui::Rect::from_min_max(egui::pos2(0.0, 30.0), egui::pos2(2560.0, 1390.0));

/// Allowed window width beyond its widest text: frame, margins and scroll bar.
const FRAME: f32 = 40.0;

/// Builds `panels` in the row within `free` over a few frames, returning each window's width and its widest text's
/// right extent from the window's left edge.
fn measure(free: egui::Rect, panels: &mut [&mut dyn DevtoolsPanel]) -> Vec<(f32, f32)> {
  let context: egui::Context = egui::Context::default();
  let mut windows: DevtoolsPanels = DevtoolsPanels::default();
  let mut texts: Vec<egui::Rect> = Vec::new();

  for _ in 0..6 {
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
      ..egui::RawInput::default()
    };
    let mut output: egui::FullOutput = context.run_ui(input, |ui| windows.show(ui.ctx(), free, panels));

    output.textures_delta.clear();
    texts = output
      .shapes
      .into_iter()
      .filter_map(|clipped| match clipped.shape {
        egui::Shape::Text(text) => Some(text.galley.rect.translate(text.pos.to_vec2())),
        _ => None,
      })
      .collect();
  }

  panels
    .iter()
    .map(|panel| {
      let window: egui::Rect = context
        .memory(|memory| memory.area_rect(windows.get_window_id(panel.get_kind())))
        .expect("the window was laid out");
      let widest: f32 = texts
        .iter()
        .filter(|text| window.contains(text.center()))
        .map(|text| text.right() - window.left())
        .fold(0.0, f32::max);

      (window.width(), widest)
    })
    .collect()
}

/// Asserts no window in `measured` is wider than its widest text plus frame.
fn assert_fits(measured: &[(f32, f32)]) {
  for &(width, widest) in measured {
    assert!(width <= widest + FRAME, "{width} wide for text reaching {widest}");
  }
}

/// Creates a table of `columns` with `rows`.
fn create_table(columns: Vec<DevtoolsTableColumn>, rows: &[&[&str]]) -> DevtoolsTable {
  let mut table: DevtoolsTable = DevtoolsTable::new(columns);

  for row in rows {
    table.push(row.iter().map(|cell| String::from(*cell)).collect());
  }

  table
}

/// Creates Zaton's heard sound as the game fills it.
pub(super) fn create_audio() -> DevtoolsAudio {
  let voice = |sound: &'static str, metres: &'static str| -> [&'static str; 9] {
    [
      sound,
      "static",
      "ambience",
      metres,
      "0.00",
      "1.00",
      "1.00 1.00 1.00",
      "virtual",
      "",
    ]
  };
  let rows: Vec<[&str; 9]> = vec![
    [
      "ambient\\trx\\background\\swamp_day",
      "channel",
      "ambience",
      "2d",
      "1.00",
      "1.00",
      "1.00 1.00 1.00",
      "real",
      "",
    ],
    voice("ambient\\house_wind1", "246.7"),
    voice("ambient\\wind_gusty_2", "454.4"),
    voice("ambient\\outdoors\\frogs_choir_3", "706.7"),
    voice("ambient\\outdoors\\frogs_choir_1", "729.9"),
    voice("ambient\\outdoors\\frogs_choir_2", "799.8"),
    voice("ambient\\outdoors\\frogs_choir_1", "830.7"),
    voice("ambient\\outdoors\\frogs_choir_3", "883.4"),
    voice("ambient\\house_wind1", "931.0"),
    voice("ambient\\outdoors\\frogs_choir_2", "1118.8"),
  ];
  let rows: Vec<&[&str]> = rows.iter().map(|row| row.as_slice()).collect();
  let mut audio: DevtoolsAudio = DevtoolsAudio::default();

  audio.settings = ["master", "music", "ambience", "world"]
    .into_iter()
    .map(|name| DevtoolsSetting {
      path: format!("audio.volumes.{name}"),
      value: Some(SettingValue::Fraction(0.5)),
      reference: DevtoolsSettingReference {
        label: String::from("High preset"),
        value: Some(SettingValue::Fraction(1.0)),
      },
      choices: Vec::new(),
      field: SettingField::from(SettingKind::Number(SettingNumber {
        min: 0.0,
        max: 1.0,
        is_integer: false,
        recommended: None,
        wasted_above: None,
      })),
    })
    .collect();
  audio.answer = Some(DevtoolsAnswerAge::Answered {
    age: Duration::from_millis(100),
  });
  audio.listener = vec![
    String::from("Heard from this view"),
    String::from("Listener at x 267.4 y 34.6 z -441.8"),
    String::from("Game time 09:05 the schedules read"),
  ];
  audio.voices = create_table(
    vec![
      DevtoolsTableColumn::text("sound"),
      DevtoolsTableColumn::text("kind"),
      DevtoolsTableColumn::text("category"),
      DevtoolsTableColumn::number("m"),
      DevtoolsTableColumn::number("gain"),
      DevtoolsTableColumn::number("occl"),
      DevtoolsTableColumn::text("through"),
      DevtoolsTableColumn::text("voice"),
      DevtoolsTableColumn::text("read"),
    ],
    &rows,
  );
  audio.music = vec![String::from("Track zaton_day_1 at 0:12 of 3:00, the schedule's pick")];
  audio.channels = create_table(
    vec![
      DevtoolsTableColumn::text("channel"),
      DevtoolsTableColumn::number("next s"),
    ],
    &[&["ambient\\trx\\background\\swamp_day", "3.0"]],
  );
  audio.mixer = vec![
    String::from("Real voices 2 of 1024 targets"),
    String::from("Mixer load 1.2% of the device's period"),
    String::from("Gains master 0.80, music 0.25, ambience 0.50, world 0.75, previews 1.00"),
  ];
  audio.acoustics = vec![String::from(
    "The acoustics run: 4096 rays a frame against 18234 walls, the listener's reverb a small hall, 0.4 ms a frame",
  )];
  audio
}

/// Creates Zaton's A-Life as the game fills it, with nearest online objects.
pub(super) fn create_alife() -> DevtoolsAlife {
  let object = |id: &'static str, section: &'static str, name: &'static str| -> [&'static str; 5] {
    [id, section, name, "66.5", "0"]
  };
  let rows: Vec<[&str; 5]> = (0..40)
    .map(|index| match index % 4 {
      0 => object("13418", "climable_object", "clmbl#42"),
      1 => object("14384", "space_restrictor", "zat_surge_hide_b400"),
      2 => object("13481", "inventory_box", "level_prefix_inventory_box_0000"),
      _ => object(
        "19945",
        "zat_stancia_trader_merc_squad",
        "zat_stancia_trader_merc_squad19945",
      ),
    })
    .collect();
  let rows: Vec<&[&str]> = rows.iter().map(|row| row.as_slice()).collect();
  let mut alife: DevtoolsAlife = DevtoolsAlife::default();

  alife.answer = DevtoolsAnswerAge::Answered {
    age: Duration::from_millis(100),
  };
  alife.status = vec![
    String::from("19982 objects, 1550 online, 393 squads of 937 members"),
    String::from("Online within 675 m of the actor, offline beyond 825 m; the next update in 155 ms"),
  ];
  alife.update = vec![String::from("Swept 19982 at tick 3637")];
  alife.objects = create_table(
    vec![
      DevtoolsTableColumn::number("id"),
      DevtoolsTableColumn::text("section"),
      DevtoolsTableColumn::text("name"),
      DevtoolsTableColumn::number("m"),
      DevtoolsTableColumn::number("since"),
    ],
    &rows,
  );
  alife
}

#[test]
fn opens_the_audio_panel_alone_as_wide_as_its_content() {
  let mut panel: DevtoolsAudioPanel = DevtoolsAudioPanel::default();

  *panel.get_audio_mut() = create_audio();

  assert_fits(&measure(FREE, &mut [&mut panel]));
}

#[test]
fn opens_the_alife_panel_alone_as_wide_as_its_content() {
  let mut panel: DevtoolsAlifePanel = DevtoolsAlifePanel::default();

  *panel.get_alife_mut() = create_alife();

  assert_fits(&measure(FREE, &mut [&mut panel]));
}

#[test]
fn holds_neither_of_two_panels_whose_content_fits_side_by_side_in_a_narrower_room() {
  // Room for both as wide as their content, not for both as wide as twice that.
  let narrow: egui::Rect = egui::Rect::from_min_max(egui::pos2(0.0, 30.0), egui::pos2(1700.0, 1390.0));
  let mut audio: DevtoolsAudioPanel = DevtoolsAudioPanel::default();
  let mut alife: DevtoolsAlifePanel = DevtoolsAlifePanel::default();

  *audio.get_audio_mut() = create_audio();
  *alife.get_alife_mut() = create_alife();

  let measured: Vec<(f32, f32)> = measure(narrow, &mut [&mut alife, &mut audio]);

  assert_fits(&measured);

  for &(width, widest) in &measured {
    assert!(width >= widest, "{width} wide cuts text reaching {widest}");
  }
}
