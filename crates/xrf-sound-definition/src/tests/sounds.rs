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
  let definitions: Option<SoundDefinitions> = SoundDefinitions::read(&layers, &mut issues);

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

/// Creates a layer of `files` with the default settings.
fn layer(name: Option<&str>, files: &[&str]) -> SoundLayer {
  SoundLayer::new(
    name.map(String::from),
    files.iter().copied().map(String::from).collect(),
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
      "[sound.shot]\nfiles = Weapons/AK74\\shot_1, \"weapons\\ak74\\shot, 2\"\n\
       pitch_variation = 0.03\nvolume_variation = 0.1\n"
    ]),
    SoundDefinition {
      pitch_variation: 0.03,
      volume_variation: 0.1,
      ..sound(vec![layer(None, &["weapons\\ak74\\shot_1", "weapons\\ak74\\shot, 2"])])
    }
  );
}

#[test]
fn a_layer_takes_a_setting_from_itself_then_the_sound_then_the_preset() {
  let shot: SoundDefinition = read_shot(&[&format!(
    "{PRESET}[sound.shot]\npreset = gunshot\nmin_distance = 9\n\
     layers.near.files = near\n\
     layers.far = {{ files = [far_1, far_2], min_distance = 100, is_occluded = false }}\n"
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
          files: vec![String::from("far_1"), String::from("far_2")],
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
    read_shot(&["[sound_rule.all]\nfiles = shot\nvolume = 0.5\n\n[sound.shot]\nfiles = shot\n"]),
    sound(vec![layer(None, &["shot"])])
  );
}

#[test]
fn a_later_layer_of_files_changes_one_layer_and_adds_another() {
  let shot: SoundDefinition = read_shot(&[
    "[sound.shot]\nlayers.near.files = near\nlayers.far = { files = [far], volume = 0.5 }\n",
    "![sound.shot]\nlayers.near.files = mine_1, mine_2\nlayers.echo.files = echo\n",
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
      "[sound.shot]\nfiles = near\n",
      "![sound.shot]\nlayers.echo.files = echo\n",
    ]),
    sound(vec![layer(None, &["near"]), layer(Some("echo"), &["echo"])])
  );
}

#[test]
fn a_patch_changes_a_field_of_a_layer_and_takes_layers_and_files_away() {
  let base: &str = "[sound.shot]\nfiles = own\nlayers.near.files = near\nlayers.far.files = far\n";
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
      "[sound.shot]\nlayers.near.files = near\n",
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
    ("files = weapons\\shot_*", "files"),
    ("files = weapons\\shot_?", "files"),
    ("layers = near", "layers"),
    ("layers.1.files = near", "layers.1"),
    ("layers.near.volume = 1", "layers.near.files"),
    ("layers.near.files = shot_*", "layers.near.files"),
    ("files = near\npitch_variation = 1", "pitch_variation"),
    ("files = near\nvolume_variation = 1.1", "volume_variation"),
    ("files = near\npreset = gunshto", "preset"),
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
  let issues: Vec<String> = refuse("layers.near = { files = [near], volume = -1 }\nlayers.far.files = far_*");

  assert_eq!(issues.len(), 2, "{issues:?}");
}

#[test]
fn a_layer_has_no_distance_for_creatures() {
  let (sounds, issues) = read(&["[sound.shot]\nlayers.near = { files = [near], noise_distance = 5 }\n"]);

  assert_eq!(sounds.unwrap()["shot"].noise_distance, 300.0);
  assert_eq!(issues.len(), 1);
  assert!(
    issues[0].starts_with("a.ltx:2: warning: [sound.shot] layers.near.noise_distance: "),
    "{issues:?}"
  );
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
    text.contains("[sound.weapons.ak74.holster]\nfiles = holster\n\n"),
    "{text}"
  );
}
