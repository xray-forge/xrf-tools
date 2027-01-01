use xrf_collections::BTreeMap;
use xrf_definition::DefinitionKey;
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_ltx::Ltx;
use xrf_sound_definition::{SoundDefinition, SoundDefinitionWriter, SoundLayer, SoundSettings};
use xrf_sound_xray_import::XraySoundImport;

use crate::import::config_section::ConfigSection;
use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::unique_name::UniqueName;
use crate::sound::named_sound::NamedSound;
use crate::sound::played_sound_layer::PlayedSoundLayer;
use crate::sound::xray_sound_file::XraySoundFile;

/// Import of the sounds that weapons and items play, each a definition named after its first recording.
#[derive(Clone, Debug, Default)]
pub(crate) struct SoundDefinitionImport {
  /// Settings that the tree's recordings have, by path.
  recordings: BTreeMap<String, SoundSettings>,
  /// Formats of the recordings that a WAV or a FLAC plays, by path.
  lossless: BTreeMap<String, XrayExtension>,
  definitions: BTreeMap<String, SoundDefinition>,
}

impl SoundDefinitionImport {
  /// Directory under a tree's `definitions` of the files, apart from those of the rules.
  const DIRECTORY: &'static str = "sounds/named";

  /// Word that ends the name in a header, so no part of a name may be it.
  const LAYERS: &'static str = "layers";

  /// Creates an import for a tree with `sounds`, of which a WAV or a FLAC plays each of `lossless`. It has the
  /// settings of the Ogg beside it, or the defaults.
  pub(crate) fn new(sounds: &[XraySoundFile], lossless: &BTreeMap<String, XrayExtension>) -> Self {
    let mut recordings: BTreeMap<String, SoundSettings> = lossless
      .keys()
      .map(|name| (name.clone(), SoundSettings::default()))
      .collect();

    recordings.extend(
      sounds
        .iter()
        .filter_map(|file| file.sound.as_ref().ok())
        .map(|NamedSound { name, imported }| (name.clone(), imported.settings)),
    );

    Self {
      recordings,
      lossless: lossless.clone(),
      definitions: BTreeMap::new(),
    }
  }

  /// Returns the name of the sound of `layers`, which `key` of `section` plays, `None` for one without a recording. The
  /// same layers give the same sound.
  pub(crate) fn add(
    &mut self,
    section: &str,
    key: &str,
    layers: &[PlayedSoundLayer<'_>],
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Option<String> {
    let mut note = |message: String| notes.push(DefinitionImportNote::of_key(section, key, message));
    let mut sound: SoundDefinition = SoundDefinition {
      layers: Vec::new(),
      noise_distance: 0.0,
      pitch_variation: 0.0,
      volume_variation: 0.0,
    };
    let mut own: Option<String> = None;
    let mut reach: Option<f32> = None;
    let mut loudest: f32 = 0.0;

    for played in layers {
      let files: Vec<String> = Self::read_files(&played.files, &mut note);
      let Some(first) = files.first() else {
        continue;
      };
      let settings: SoundSettings = self.choose_settings(&files, played.is_typed, &mut note);
      let name: Option<String> = own.as_ref().map(|own| Self::name_layer(first, own, &sound.layers));

      own.get_or_insert_with(|| first.clone());

      // Creatures hear the whole sound as far as its farthest recording, and one played louder no farther than that.
      let factor: f32 = played.volume.min(1.0);

      loudest = loudest.max(factor);

      for own in files.iter().filter_map(|file| self.recordings.get(file)) {
        let distance: f32 = own.noise_distance * factor;

        reach = Some(reach.map_or(distance, |farthest| farthest.max(distance)));
      }

      sound.layers.push(SoundLayer::new(
        name,
        files.iter().map(|file| self.format_file(file)).collect(),
        &SoundSettings {
          volume: settings.volume * played.volume,
          ..settings
        },
      ));
    }

    sound.noise_distance = reach.unwrap_or(SoundSettings::default().noise_distance * loudest);

    let base: String = Self::name_sound(&own?);
    let name: String = UniqueName::find(&base, |name| {
      self.definitions.get(name).is_none_or(|other| *other == sound)
    });

    self.definitions.insert(name.clone(), sound);

    Some(name)
  }

  /// Returns the name of the sound of the one recording that `key` of `section` names, which X-Ray plays by the
  /// recording's own type; `None` for a key without any.
  pub(crate) fn add_recording(
    &mut self,
    section: ConfigSection<'_>,
    key: &str,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Option<String> {
    let file: &str = section.get(key).map(str::trim).filter(|file| !file.is_empty())?;
    let layer: PlayedSoundLayer<'_> = PlayedSoundLayer {
      files: vec![file],
      volume: 1.0,
      is_typed: false,
    };

    self.add(section.get_name(), key, &[layer], notes)
  }

  /// Returns the files of the definitions, one for each directory right under `sounds`.
  ///
  /// # Errors
  ///
  /// Returns an error when the formatter refuses a file's text.
  pub(crate) fn write(self) -> XrfResult<Vec<DefinitionImportFile>> {
    let mut groups: BTreeMap<String, BTreeMap<String, SoundDefinition>> = BTreeMap::new();

    for (name, sound) in self.definitions {
      let group: &str = name.split('.').next().unwrap_or(&name);

      groups.entry(String::from(group)).or_default().insert(name, sound);
    }

    groups
      .into_iter()
      .map(|(group, sounds)| {
        Ok(DefinitionImportFile {
          path: format!("{}/{group}.ltx", Self::DIRECTORY),
          definitions: sounds.len(),
          text: Ltx::format_from_str(&SoundDefinitionWriter::write_sounds(&sounds))?,
        })
      })
      .collect()
  }

  /// Returns the paths of `files` as the tree has them, each once.
  fn read_files(files: &[&str], note: &mut impl FnMut(String)) -> Vec<String> {
    let mut read: Vec<String> = Vec::new();

    for file in files {
      // X-Ray takes what follows the last dot of a name for its extension (`strext`), which a file's own has too.
      match XraySoundImport::name_sound(file) {
        Ok(path) if read.contains(&path) => {}
        Ok(path) => read.push(path),
        Err(error) => note(format!("names no sound that can be written: {error}")),
      }
    }

    read
  }

  /// Returns the settings of a layer of `files`: those of the first recording that the tree has, or the defaults
  /// without any. Walls muffle one that `is_typed`, whatever its recordings say.
  fn choose_settings(&self, files: &[String], is_typed: bool, note: &mut impl FnMut(String)) -> SoundSettings {
    let mut chosen: Option<SoundSettings> = None;

    for file in files {
      let Some(recorded) = self.recordings.get(file) else {
        if !self.recordings.is_empty() {
          note(format!("plays '{file}', which the tree does not have or cannot read"));
        }

        continue;
      };
      let settings: SoundSettings = SoundSettings {
        is_occluded: is_typed || recorded.is_occluded,
        ..*recorded
      };
      let first: &SoundSettings = chosen.get_or_insert(settings);

      if !Self::play_alike(&settings, first) {
        note(format!(
          "plays '{file}' as the first of its layer, at volume {} from {} to {} m; its own are {} and {} to {} m",
          first.volume,
          first.min_distance,
          first.max_distance,
          settings.volume,
          settings.min_distance,
          settings.max_distance,
        ));
      }
    }

    chosen.unwrap_or_default()
  }

  /// Returns whether both settings play a recording alike, however far creatures hear it.
  fn play_alike(one: &SoundSettings, other: &SoundSettings) -> bool {
    SoundSettings {
      noise_distance: other.noise_distance,
      ..*one
    } == *other
  }

  /// Returns the full path of the recording at `path`.
  fn format_file(&self, path: &str) -> String {
    let extension: XrayExtension = self.lossless.get(path).copied().unwrap_or(XrayExtension::Ogg);

    format!("sounds\\{path}.{extension}")
  }

  /// Returns the name of a sound whose first recording is at `path`, with dots between the directories.
  fn name_sound(path: &str) -> String {
    path
      .split('\\')
      .map(DefinitionKey::clean_name)
      .map(|name| if name == Self::LAYERS { format!("{name}_") } else { name })
      .collect::<Vec<String>>()
      .join(".")
  }

  /// Returns the name of a layer after `layers` whose first recording is at `path`: its directory, or the recording's
  /// own name where that of the first layer, at `own`, is in the same one.
  fn name_layer(path: &str, own: &str, layers: &[SoundLayer]) -> String {
    let find_directory = |path: &str| path.rsplit_once('\\').map(|(directory, _)| String::from(directory));
    let directory: Option<String> = find_directory(path);
    let named: &str = directory
      .as_deref()
      .filter(|_| find_directory(own) != directory)
      .unwrap_or(path);
    let named: &str = named.rsplit('\\').next().unwrap_or(named);
    let mut base: String = DefinitionKey::clean_name(named.trim_start_matches('_'));

    // A number would be a place in a list.
    if base.bytes().all(|it| it.is_ascii_digit()) {
      base.insert(0, '_');
    }

    UniqueName::find(&base, |name| {
      layers.iter().all(|layer| layer.name.as_deref() != Some(name))
    })
  }
}
