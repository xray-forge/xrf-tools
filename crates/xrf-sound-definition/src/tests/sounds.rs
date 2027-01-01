use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};

use crate::definition::{SoundDefinitionWriter, SoundDefinitions};
use crate::settings::SoundSettings;
use crate::sound::{SoundDefinition, SoundLayer};

const PRESET: &str = "[sound_preset.gunshot]\nmin_distance = 5\nvolume = 2\nnoise_distance = 200\n\n";

/// Reads `layers`, the text of one file each, and returns the sounds and the issues as lines.
fn read(layers: &[&str]) -> (Option<BTreeMap<String, SoundDefinition>>, Vec<String>) {
  let layers: Vec<DefinitionLayer> = layers
    .iter()
    .map(|text| DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("a.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
    })
    .collect();
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let definitions: SoundDefinitions = SoundDefinitions::read(&layers, &mut issues);
  let definitions: Option<SoundDefinitions> = (issues.count_failures() == 0).then_some(definitions);

  (
    definitions.map(|it| it.sounds),
    issues.iter().map(ToString::to_string).collect(),
  )
}

/// Reads the sound `shot` of `layers`, which have no issue.
fn read_shot(layers: &[&str]) -> SoundDefinition {
  let (sounds, issues) = read(layers);

  assert_eq!(issues, Vec::<String>::new());

  sounds.unwrap().remove("shot").unwrap()
}

/// Returns the issues of the sound with `fields`, which is refused.
fn refuse(fields: &str) -> Vec<String> {
  let (sounds, issues) = read(&[&format!("[sound.shot]\n{fields}\n")]);

  assert!(sounds.is_none(), "{fields}");

  issues
}

/// Creates a layer of `files`, each an Ogg under `sounds`, with the default settings.
fn layer(name: Option<&str>, files: &[&str]) -> SoundLayer {
  SoundLayer::new(
    name.map(String::from),
    files.iter().map(|file| format!("sounds\\{file}.ogg")).collect(),
    &SoundSettings::default(),
  )
}

fn sound(layers: Vec<SoundLayer>) -> SoundDefinition {
  SoundDefinition {
    layers,
    noise_distance: 300.0,
    pitch_variation: 0.0,
    volume_variation: 0.0,
  }
}

#[test]
fn a_sound_may_list_its_files_itself() {
  assert_eq!(
    read_shot(&[
      "[sound.shot]\nfiles = Sounds/Weapons/AK74\\shot_1.ogg, \"sounds\\weapons\\ak74\\shot, 2.wav\"\n\
       pitch_variation = 0.03\nvolume_variation = 0.1\n"
    ]),
    SoundDefinition {
      pitch_variation: 0.03,
      volume_variation: 0.1,
      ..sound(vec![SoundLayer {
        files: vec![
          String::from("sounds\\weapons\\ak74\\shot_1.ogg"),
          String::from("sounds\\weapons\\ak74\\shot, 2.wav"),
        ],
        ..layer(None, &[])
      }])
    }
  );
}

#[test]
fn a_layer_takes_a_setting_from_itself_then_the_sound_then_the_preset() {
  let shot: SoundDefinition = read_shot(&[&format!(
    "{PRESET}[sound.shot]\npreset = gunshot\nmin_distance = 9\n\
     layers.near.files = sounds\\near.ogg\n\
     layers.far = {{ files = [sounds\\far_1.ogg, sounds\\far_2.ogg], min_distance = 100, is_occluded = false }}\n"
  )]);
  let near: SoundLayer = SoundLayer {
    min_distance: 9.0,
    volume: 2.0,
    ..layer(Some("near"), &["near"])
  };

  assert_eq!(
    shot,
    SoundDefinition {
      noise_distance: 200.0,
      ..sound(vec![
        near.clone(),
        SoundLayer {
          name: Some(String::from("far")),
          files: layer(None, &["far_1", "far_2"]).files,
          min_distance: 100.0,
          is_occluded: false,
          ..near
        }
      ])
    }
  );
}

#[test]
fn a_rule_gives_a_sound_nothing() {
  assert_eq!(
    read_shot(&["[sound_rule.all]\nfiles = shot\nvolume = 0.5\n\n[sound.shot]\nfiles = sounds\\shot.ogg\n"]),
    sound(vec![layer(None, &["shot"])])
  );
}

#[test]
fn a_later_layer_of_files_changes_one_layer_and_adds_another() {
  let shot: SoundDefinition = read_shot(&[
    "[sound.shot]\nlayers.near.files = sounds\\near.ogg\nlayers.far = { files = [sounds\\far.ogg], volume = 0.5 }\n",
    "![sound.shot]\nlayers.near.files = sounds\\mine_1.ogg, sounds\\mine_2.ogg\nlayers.echo.files = sounds\\echo.ogg\n",
  ]);

  assert_eq!(
    shot,
    sound(vec![
      layer(Some("near"), &["mine_1", "mine_2"]),
      SoundLayer {
        volume: 0.5,
        ..layer(Some("far"), &["far"])
      },
      layer(Some("echo"), &["echo"]),
    ])
  );
}

#[test]
fn a_patch_adds_a_layer_to_a_sound_that_lists_its_files_itself() {
  assert_eq!(
    read_shot(&[
      "[sound.shot]\nfiles = sounds\\near.ogg\n",
      "![sound.shot]\nlayers.echo.files = sounds\\echo.ogg\n",
    ]),
    sound(vec![layer(None, &["near"]), layer(Some("echo"), &["echo"])])
  );
}

#[test]
fn a_patch_changes_a_field_of_a_layer_and_takes_layers_and_files_away() {
  let base: &str =
    "[sound.shot]\nfiles = sounds\\own.ogg\nlayers.near.files = sounds\\near.ogg\nlayers.far.files = sounds\\far.ogg\n";
  let far: SoundLayer = SoundLayer {
    volume: 0.5,
    ..layer(Some("far"), &["far"])
  };

  assert_eq!(
    read_shot(&[base, "![sound.shot]\nlayers.far.volume = 0.5\n!layers.near\n!files\n"]),
    sound(vec![far])
  );
  assert_eq!(
    read_shot(&[base, "![sound.shot]\n!layers\n"]),
    sound(vec![layer(None, &["own"])])
  );
}

#[test]
fn a_sound_without_a_recording_is_refused_where_it_lost_the_last_one() {
  assert_eq!(
    refuse("volume = 1"),
    ["a.ltx:1: failure: [sound.shot]: has no recording: write its 'files' or its 'layers'"]
  );
  assert_eq!(
    read(&[
      "[sound.shot]\nlayers.near.files = sounds\\near.ogg\n",
      "![sound.shot]\nvolume = 1\n!layers.near\n"
    ])
    .1,
    ["a.ltx:3: failure: [sound.shot]: has no recording: write its 'files' or its 'layers'"]
  );
}

#[test]
fn what_is_malformed_is_reported_once() {
  for (fields, path) in [
    ("files = []", "files"),
    ("files = \"\"", "files"),
    ("files = { path = near }", "files"),
    ("files = sounds\\weapons\\shot_*.ogg", "files"),
    ("files = sounds\\weapons\\shot_?.ogg", "files"),
    ("files = weapons\\shot", "files"),
    ("files = weapons\\shot.ogg", "files"),
    ("files = sounds\\weapons\\shot", "files"),
    ("files = sounds\\weapons\\shot.mp3", "files"),
    ("layers = near", "layers"),
    ("layers.1.files = sounds\\near.ogg", "layers.1"),
    ("layers.near.volume = 1", "layers.near.files"),
    ("layers.near.files = sounds\\shot_*.ogg", "layers.near.files"),
    ("files = sounds\\near.ogg\npitch_variation = 1", "pitch_variation"),
    ("files = sounds\\near.ogg\nvolume_variation = 1.1", "volume_variation"),
    ("files = sounds\\near.ogg\npreset = gunshto", "preset"),
  ] {
    let issues: Vec<String> = refuse(fields);

    assert_eq!(issues.len(), 1, "{fields}: {issues:?}");
    assert!(
      issues[0].contains(&format!(" failure: [sound.shot] {path}: ")),
      "{fields}: {issues:?}"
    );
  }
}

#[test]
fn every_wrong_layer_is_reported() {
  let issues: Vec<String> =
    refuse("layers.near = { files = [sounds\\near.ogg], volume = -1 }\nlayers.far.files = sounds\\far_*.ogg");

  assert_eq!(issues.len(), 2, "{issues:?}");
}

#[test]
fn a_layer_has_no_distance_for_creatures() {
  let (sounds, issues) = read(&["[sound.shot]\nlayers.near = { files = [sounds\\near.ogg], noise_distance = 5 }\n"]);

  assert_eq!(sounds.unwrap()["shot"].noise_distance, 300.0);
  assert_eq!(issues.len(), 1);
  assert!(
    issues[0].starts_with("a.ltx:2: warning: [sound.shot] layers.near.noise_distance: "),
    "{issues:?}"
  );
}

#[test]
fn a_layer_of_defaults_beside_an_own_one_of_others_reads_back_exactly() {
  let own: SoundLayer = SoundLayer {
    min_distance: 5.0,
    max_distance: 200.0,
    volume: 2.0,
    is_occluded: false,
    ..layer(None, &["shot"])
  };
  let sounds: BTreeMap<String, SoundDefinition> = BTreeMap::from([(
    String::from("weapons.ak74.shot"),
    sound(vec![own, layer(Some("far"), &["far"])]),
  )]);
  let text: String = SoundDefinitionWriter::write_sounds(&sounds);

  assert_eq!(read(&[&text]), (Some(sounds), Vec::new()), "{text}");
}

#[test]
fn what_is_written_reads_back_exactly() {
  let near: SoundLayer = SoundLayer {
    min_distance: 0.000_012_345_678,
    max_distance: 16_777_215.0,
    volume: 1.0 / 3.0,
    is_occluded: false,
    ..layer(
      None,
      &[
        "weapons\\draw; slow",
        "weapons\\hide; [1]",
        "голос\\крик, 1",
        "$no_sound",
      ],
    )
  };
  let sounds: BTreeMap<String, SoundDefinition> = BTreeMap::from([
    (
      String::from("weapons.ak74.shot"),
      SoundDefinition {
        noise_distance: 0.0,
        pitch_variation: 0.1 + 0.2,
        volume_variation: 1.0,
        layers: vec![
          layer(None, &["own"]),
          SoundLayer {
            name: Some(String::from("near")),
            ..near.clone()
          },
          layer(Some("far"), &["far"]),
        ],
      },
    ),
    (String::from("weapons.ak74.draw"), sound(vec![near])),
    (
      String::from("weapons.ak74.holster"),
      sound(vec![layer(None, &["holster"])]),
    ),
  ]);
  let text: String = SoundDefinitionWriter::write_sounds(&sounds);

  assert_eq!(read(&[&text]), (Some(sounds), Vec::new()), "{text}");
  assert!(
    text.contains("[sound.weapons.ak74.holster]\nfiles = sounds\\holster.ogg\n\n"),
    "{text}"
  );
}

#[test]
fn distances_that_cut_a_sound_off_are_warned_of_once_where_they_are_set() {
  let (sounds, issues) = read(&["[sound_preset.near]\nmax_distance = 0.5\n\n\
     [sound.by_preset]\npreset = near\nfiles = sounds\\a.ogg\n\n\
     [sound.by_itself]\nmin_distance = 400\n\
     layers.a = { files = [sounds\\a.ogg] }\nlayers.b = { files = [sounds\\b.ogg] }\n\
     layers.c = { files = [sounds\\c.ogg], max_distance = 350 }\n\
     layers.d = { files = [sounds\\d.ogg], max_distance = 500 }\n"]);

  assert!(sounds.is_some());
  assert_eq!(
    issues,
    [
      "a.ltx:2: warning: [sound_preset.near] max_distance: silences it from 0.5 m, and it plays at full volume up to 1 m",
      "a.ltx:9: warning: [sound.by_itself] min_distance: silences it from 300 m, and it plays at full volume up to 400 m",
      "a.ltx:12: warning: [sound.by_itself] layers.c.max_distance: silences it from 350 m, and it plays at full volume up \
       to 400 m",
    ]
  );
}
