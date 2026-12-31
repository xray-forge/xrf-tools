use std::sync::Arc;
use std::time::Duration;

use xray_level::LevelVisualsChunk;
use xrf_audio::AudioAssetSource;
use xrf_engine_target::{XrayEngine, XrayEngineResolution};
use xrf_level_source::fixtures::new_level;
use xrf_level_source::{LevelSource, SelectedLevel};
use xrf_ltx::LtxStandardDialect;
use xrf_session::{SessionId, SessionPart, SessionSnapshot};
use xrf_sound::fixtures::WaveFixture;
use xrf_sound_definition::{SoundDefinitions, SoundPaths, SoundSettings};
use xrf_sound_xray_import::fixtures::SoundFixture;
use xrf_testing::GeneratedTree;
use xrf_vfs::{
  XrayCachePolicy, XrayDiskReading, XrayInputAnswer, XrayInputRecord, XrayMountMode, XrayRevision, XrayRoots,
  XraySearch, XrayTransaction, XrayVfs, XrayVfsHost,
};
use xrf_world::{WorldSound, WorldSoundInfo};

use crate::sound::{LevelSoundAssets, LevelSoundFileCache, LevelSoundFileEntry, LevelSoundFiles, LevelSoundFilesPart};

const KEPT: WorldSoundInfo = WorldSoundInfo {
  length: Duration::from_secs(3),
  is_stereo: false,
  min_distance: 2.0,
  max_distance: 40.0,
  base_volume: 1.0,
};

const RULES: &str =
  "[sound_preset.near]\nmax_distance = 20\n\n[sound_rule.ambient]\ndirectory = ambient\npreset = near\n";

/// Tree of its own for a test, whose changes a new search finds.
struct SoundTree {
  tree: GeneratedTree,
  host: Arc<XrayVfsHost>,
  roots: XrayRoots,
}

impl SoundTree {
  /// Creates the tree called `name`, with `files` beside the sound `ambient\drip`, whose comment says 40 metres.
  fn new(name: &str, files: &[(&str, &str)]) -> Self {
    let tree: GeneratedTree = GeneratedTree::create(&format!("level_sound_files/{name}")).expect("the tree is created");
    let sound: Vec<u8> = SoundFixture::heard_up_to(40.0).render_ogg().expect("the sound renders");

    tree
      .write("sounds/ambient/drip.ogg", sound)
      .expect("the sound is written");

    for (path, text) in files {
      tree.write(path, text).expect("the file is written");
    }

    Self {
      host: Arc::new(XrayVfsHost::new(
        XrayVfs::new().with_cache_policy(XrayCachePolicy::configs()),
      )),
      roots: XrayRoots::one(tree.get_root().to_path_buf(), XrayMountMode::Directory),
      tree,
    }
  }

  fn search(&self) -> XraySearch {
    self.host.search(&self.roots).expect("the tree mounts")
  }

  fn write(&self, path: &str, text: impl Into<Vec<u8>>) {
    let transaction: XrayTransaction = XrayTransaction::new(&self.search())
      .with_write(path, text)
      .expect("a logical path");

    self.host.commit(&transaction).expect("the file is written");
  }

  /// Writes a file as another program does, and looks at the disk again.
  fn write_outside(&self, path: &str, text: &str) {
    let search: XraySearch = self.search();

    self.tree.write(path, text).expect("the file is written");

    let reading: XrayDiskReading = self.host.read_again(search.get_vfs(), &search);

    self
      .host
      .apply_changed_on_disk(&search, reading)
      .expect("the disk reads");
  }

  /// Returns a level opened over the tree, with nothing read yet.
  fn open_level(&self) -> SessionSnapshot<SelectedLevel> {
    SessionSnapshot::new(
      SessionId::generate(),
      SelectedLevel {
        source: level(),
        roots: self.roots.clone(),
        dialect: Arc::new(LtxStandardDialect),
        engine: XrayEngineResolution::named(XrayEngine::Vanilla),
        level: new_level(&[]),
        visuals: LevelVisualsChunk { visuals: Vec::new() },
        outlines: Vec::new(),
        derived_data: None,
      },
    )
  }

  fn read_cache(&self) -> LevelSoundFileCache {
    LevelSoundFileCache::read(&level(), &self.search())
  }

  /// Returns the distance up to which `reference` is heard, `None` for a sound without info.
  fn read_distance(&self, cache: &LevelSoundFileCache, reference: &str) -> Option<f32> {
    LevelSoundFiles::new(&self.search(), cache)
      .get(reference)
      .info
      .map(|info| info.max_distance)
  }
}

fn level() -> LevelSource {
  LevelSource::Asset {
    logical_path: String::from("levels\\fixture"),
  }
}

// No root holds the file, so a sound with info came from the kept entry.
fn read_with_kept(answers: [XrayInputAnswer; 2], sidecar: XrayInputAnswer) -> WorldSound {
  let search: XraySearch = XraySearch::new(Arc::new(XrayVfs::new()));
  let cache: LevelSoundFileCache = LevelSoundFileCache::default();

  cache.insert(
    "ambient\\drip",
    LevelSoundFileEntry {
      answers: Some(answers.to_vec()),
      sidecar: Some(sidecar),
      info: Some(KEPT),
    },
  );

  LevelSoundFiles::new(&search, &cache).get(" ambient\\drip ")
}

// Later snapshots share the cache, so a reader of an older one can insert its result late.
#[test]
fn takes_what_was_kept_only_of_files_its_snapshot_answers_alike() {
  let search: XraySearch = XraySearch::new(Arc::new(XrayVfs::new()));
  let [wave, ogg]: [XrayInputAnswer; 2] = SoundPaths::new("ambient\\drip")
    .expect("a logical path")
    .answer(&search)
    .try_into()
    .expect("a WAV and an Ogg");
  let sidecar: XrayInputAnswer = search
    .answer_file(&SoundDefinitions::format_sidecar_path("ambient\\drip"))
    .expect("a logical path");
  let older = |answer: XrayInputAnswer| XrayInputAnswer {
    source: answer.source,
    revision: if answer.revision == XrayRevision::MOUNTED {
      XrayRevision::MOUNTED.next()
    } else {
      XrayRevision::MOUNTED
    },
  };

  assert_eq!(read_with_kept([wave, ogg], sidecar).info, Some(KEPT));
  assert_eq!(read_with_kept([older(wave), ogg], sidecar).info, None, "another WAV");
  assert_eq!(read_with_kept([wave, older(ogg)], sidecar).info, None, "another Ogg");
  assert_eq!(
    read_with_kept([wave, ogg], older(sidecar)).info,
    None,
    "another file beside it"
  );
}

#[test]
fn plays_by_the_comment_only_in_a_tree_that_declares_nothing() {
  let plain: SoundTree = SoundTree::new("plain", &[]);
  let ruled: SoundTree = SoundTree::new("ruled", &[("definitions/sounds/ambient.ltx", RULES)]);
  // One rule for other sounds is enough for the defaults to replace the comment.
  let elsewhere: SoundTree = SoundTree::new(
    "elsewhere",
    &[(
      "definitions/sounds/music.ltx",
      "[sound_rule.music]\ndirectory = music\nvolume = 0.5\n",
    )],
  );

  assert_eq!(plain.read_distance(&plain.read_cache(), "ambient\\drip"), Some(40.0));
  assert_eq!(ruled.read_distance(&ruled.read_cache(), "Ambient\\Drip"), Some(20.0));
  assert_eq!(
    elsewhere.read_distance(&elsewhere.read_cache(), "ambient\\drip"),
    Some(300.0)
  );
}

#[test]
fn gives_no_info_to_a_sound_that_only_a_rule_knows() {
  let tree: SoundTree = SoundTree::new("missing", &[("definitions/sounds/ambient.ltx", RULES)]);

  assert_eq!(tree.read_distance(&tree.read_cache(), "ambient\\gone"), None);
}

#[test]
fn plays_by_the_comments_when_a_definition_is_refused() {
  let tree: SoundTree = SoundTree::new(
    "refused",
    &[(
      "definitions/sounds/ambient.ltx",
      "[sound_rule.ambient]\ndirectory = ambient\nmax_distance = -1\n",
    )],
  );

  assert_eq!(tree.read_distance(&tree.read_cache(), "ambient\\drip"), Some(40.0));
}

#[test]
fn hears_a_change_of_the_file_beside_a_sound_and_of_the_definitions() {
  let tree: SoundTree = SoundTree::new("changed", &[]);
  let record: XrayInputRecord = XrayInputRecord::new();
  let cache: LevelSoundFileCache = LevelSoundFileCache::read(&level(), &tree.search().with_recording(&record));

  assert_eq!(tree.read_distance(&cache, "ambient\\drip"), Some(40.0));

  tree.write("sounds\\ambient\\drip.ltx", "max_distance = 7\n");

  assert_eq!(tree.read_distance(&cache, "ambient\\drip"), Some(7.0));

  tree.write_outside("sounds\\ambient\\drip.ltx", "max_distance = 12\n");

  assert_eq!(tree.read_distance(&cache, "ambient\\drip"), Some(12.0));
  assert!(
    record.is_current_in(tree.search().get_vfs()),
    "the definitions are the same"
  );

  tree.write("definitions\\sounds\\ambient.ltx", RULES);

  assert!(!record.is_current_in(tree.search().get_vfs()), "the first definition");

  let record: XrayInputRecord = XrayInputRecord::new();

  LevelSoundFileCache::read(&level(), &tree.search().with_recording(&record));
  tree.write_outside(
    "definitions\\sounds\\ambient.ltx",
    "[sound_rule.ambient]\ndirectory = ambient\n",
  );

  assert!(!record.is_current_in(tree.search().get_vfs()), "an edited one");
}

#[test]
fn a_wave_put_beside_an_ogg_plays_in_its_place_until_it_is_gone() {
  let tree: SoundTree = SoundTree::new("wave", &[]);
  let cache: LevelSoundFileCache = tree.read_cache();
  let assets: LevelSoundAssets =
    LevelSoundAssets::new(Arc::clone(&tree.host), tree.roots.clone(), String::from("fixture"));
  let read = || {
    let sound: WorldSound = LevelSoundFiles::new(&tree.search(), &cache).get("ambient\\drip");

    (
      sound.info.expect("the sound loads"),
      assets.read_sound(" ambient\\drip ").expect("the sound reads"),
      assets.get_sound_version("ambient\\drip"),
    )
  };
  let wave: Vec<u8> = WaveFixture::sound(8_000, 2, &[0; 8_000]);
  let ogg = read();

  tree.write("sounds\\ambient\\drip.wav", wave.clone());

  let (info, bytes, version) = read();

  assert_eq!(
    info,
    WorldSoundInfo {
      length: Duration::from_millis(500),
      is_stereo: true,
      ..WorldSoundInfo::default()
    },
    "a WAV has no comment, so its settings are the defaults"
  );
  assert_eq!(bytes, Some(wave));
  assert_ne!(version, ogg.2);

  let transaction: XrayTransaction = XrayTransaction::new(&tree.search())
    .with_delete("sounds\\ambient\\drip.wav")
    .expect("a logical path");

  tree.host.commit(&transaction).expect("the file is deleted");

  let (info, bytes, _) = read();

  assert_eq!((info, bytes), (ogg.0, ogg.1));
}

#[test]
fn a_wave_with_more_channels_than_the_audio_plays_does_not_load() {
  let tree: SoundTree = SoundTree::new("channels", &[]);

  tree.write("sounds\\ambient\\drip.wav", WaveFixture::sound(8_000, 6, &[0; 4_800]));

  let sound: WorldSound = LevelSoundFiles::new(&tree.search(), &tree.read_cache()).get("ambient\\drip");

  assert_eq!(sound.info, None);
}

#[test]
fn an_open_level_lets_go_of_its_sounds_when_what_sets_them_changes() {
  let tree: SoundTree = SoundTree::new("session", &[("definitions/sounds/ambient.ltx", RULES)]);

  for (path, bytes) in [
    ("sounds\\ambient\\drip.ltx", b"max_distance = 7\n".to_vec()),
    ("sounds\\ambient\\drip.wav", WaveFixture::sound(8_000, 1, &[0; 800])),
    (
      "definitions\\sounds\\ambient.ltx",
      b"[sound_rule.ambient]\ndirectory = ambient\n".to_vec(),
    ),
    ("definitions\\sounds\\weapons\\ak74.ltx", Vec::new()),
  ] {
    let level: SessionSnapshot<SelectedLevel> = tree.open_level();
    let sound: WorldSound = LevelSoundFilesPart::with_files(&level, &tree.search(), |files| files.get("ambient\\drip"));

    assert!(sound.info.is_some());
    assert!(
      level.parts.to_current(tree.search().get_vfs()).stale.is_empty(),
      "{path}"
    );

    tree.write(path, bytes);

    assert_eq!(
      level.parts.to_current(tree.search().get_vfs()).stale,
      [LevelSoundFilesPart::NAME],
      "{path}"
    );
  }
}

#[test]
fn a_full_path_plays_that_file_with_no_settings_of_the_tree() {
  let tree: SoundTree = SoundTree::new(
    "full_path",
    &[
      ("definitions/sounds/ambient.ltx", RULES),
      ("sounds/ambient/drip.ltx", "max_distance = 7\n"),
    ],
  );
  let cache: LevelSoundFileCache = tree.read_cache();

  assert_eq!(tree.read_distance(&cache, "ambient\\drip"), Some(7.0));
  assert_eq!(
    tree.read_distance(&cache, "sounds\\ambient\\drip.ogg"),
    Some(SoundSettings::default().max_distance)
  );
  assert_eq!(tree.read_distance(&cache, "sounds\\ambient\\drip.wav"), None);
}
