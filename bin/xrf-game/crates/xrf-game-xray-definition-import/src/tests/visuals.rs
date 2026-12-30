use std::path::PathBuf;

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_config::ConfigFile;
use xrf_game_definition::DefinitionLoader;
use xrf_game_health::DefinedVisual;
use xrf_game_state::GameDefinitions;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoots};

use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[High_Resistance]
burn_immunity = 1
shock_immunity = 1
chemical_burn_immunity = 1
radiation_immunity = 1
telepatic_immunity = 1
wound_immunity = 1
fire_wound_immunity = 0.25
strike_immunity = 1
explosion_immunity = 0.5

[vest]
default = 1, 0.05
bip01_spine = 1, 0.45
bip01_pelvis = 1, 0.45
bip01_head = 1

[hood]
hit_fraction_npc = 0.6
ap_scale = 0.8
bip01_head = 1, 0.2, 1
";

/// Text that several visuals hold, an include of one config.
const VEST: &str = "#include \"models\\capture\\vest.ltx\"\r\n\0";

/// Returns a model that holds `user_data` and nothing else.
fn model(user_data: &str) -> Vec<u8> {
  let size: u32 = u32::try_from(user_data.len()).expect("a short text");

  [&17_u32.to_le_bytes()[..], &size.to_le_bytes()[..], user_data.as_bytes()].concat()
}

/// Imports a tree of [`SYSTEM`] whose meshes directory holds `models`, named with their extension.
fn import(name: &str, models: &[(&str, Vec<u8>)]) -> XrayDefinitionImport {
  let models: Vec<(String, Vec<u8>)> = models
    .iter()
    .map(|(model, bytes)| (format!("meshes/{model}"), bytes.clone()))
    .collect();
  let files: Vec<(&str, Vec<u8>)> = [
    ("configs/system.ltx", SYSTEM),
    (
      "configs/models/capture/vest.ltx",
      "[immunities]\nimmunities_sect = high_resistance\n[bone_protection]\nbones_protection_sect = vest\n",
    ),
    ("configs/broken.ltx", "[broken\n"),
  ]
  .into_iter()
  .map(|(path, text)| (path, text.as_bytes().to_vec()))
  .chain(models.iter().map(|(path, bytes)| (path.as_str(), bytes.clone())))
  .collect();
  let root: PathBuf = GeneratedTree::fill(&format!("game/import-visuals-{name}"), &files).expect("the tree is written");
  let project: LtxProject = LtxProject::open_at_roots_opt(
    &XrayRoots::one(root, XrayMountMode::Auto),
    Some("configs"),
    LtxProjectOptions::default(),
  )
  .expect("the project opens");
  let system: ConfigFile = ConfigFile::of_resolution("system.ltx", project.system_ltx().expect("resolved"));

  XrayDefinitionImport::read_tree(&project, &system, None).expect("imported")
}

fn find_text(import: &XrayDefinitionImport, path: &str) -> Option<String> {
  import
    .files
    .iter()
    .find(|file| file.path == path)
    .map(|file| file.text.replace("\r\n", "\n"))
}

fn list_notes(import: &XrayDefinitionImport) -> Vec<String> {
  import.notes.iter().map(ToString::to_string).collect()
}

#[test]
fn writes_what_visuals_name_once_and_the_game_reads_it_back() {
  let import: XrayDefinitionImport = import(
    "written",
    &[
      ("actors/hero/Hero_1.ogf", model(VEST)),
      ("actors/hero/hero_2.ogf", model(VEST)),
      (
        "actors/hood.ogf",
        model("[bone_protection]\nbones_protection_sect = hood\n"),
      ),
      ("dynamics/box.ogf", model("[capture]\nbone = lid\n")),
    ],
  );

  assert_eq!(list_notes(&import), Vec::<String>::new());
  assert_eq!(
    find_text(&import, "creatures/visuals.ltx").as_deref(),
    Some(
      "[armor.vest]\nbullets.hit_fraction = 0.1\nbullets.default_armor = 0.05\n\
       bullets.plates.1 = { bones = [bip01_spine, bip01_pelvis], armor = 0.45 }\n\
       bullets.plates.2 = { bones = [bip01_head], armor = 0 }\n\n\
       [creature_visual.actors.hero.hero_1]\nimmunities = high_resistance\narmor = vest\n\n\
       [creature_visual.actors.hero.hero_2]\nimmunities = high_resistance\narmor = vest\n\n\
       [armor.hood]\nbullets.hit_fraction = 0.6\nbullets.piercing_scale = 0.8\n\
       bullets.plates.1 = { bones = [bip01_head], armor = 0.2 }\n\n\
       [creature_visual.actors.hood]\narmor = hood\n"
    )
  );
  assert_eq!(
    find_text(&import, "creatures/immunities.ltx").as_deref(),
    Some("[hit_immunities.high_resistance.factors]\nbullet = 0.25\nexplosion = 0.5\n")
  );
  assert_eq!(import.issues.iter().count(), 0, "{:?}", import.issues);

  let mut loader: DefinitionLoader = DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: import
        .files
        .iter()
        .map(|file| DefinitionSource {
          path: file.path.clone(),
          bytes: file.text.clone().into_bytes(),
        })
        .collect(),
    }],
  );
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, None);
  let hero: &DefinedVisual = definitions
    .creatures
    .visuals
    .get("actors\\hero\\hero_1")
    .expect("a visual");
  let armor = |bone: &str| {
    hero
      .armor
      .as_ref()
      .map(|armor| armor.bullets.get_armor(Some(bone)))
      .expect("an armour")
  };

  assert_eq!(
    ["BIP01_Spine", "bip01_head", "bip01_neck"].map(armor),
    [0.45, 0.0, 0.05]
  );
  assert_eq!(
    hero
      .immunities
      .as_ref()
      .and_then(|immunities| immunities.factors.get("bullet").copied()),
    Some(0.25)
  );
  assert!(definitions.creatures.visuals.get("dynamics\\box").is_none());
}

#[test]
fn notes_what_a_visual_names_and_the_tree_lacks() {
  let import: XrayDefinitionImport = import(
    "notes",
    &[
      (
        "a.ogf",
        model("[immunities]\nburn_immunity = 0.5\n[bone_protection]\nbones_protection_sect = lost\n"),
      ),
      ("b.ogf", model("#include \"broken.ltx\"\n")),
      (
        "c.ogf",
        [&17_u32.to_le_bytes()[..], &100_u32.to_le_bytes()[..], b"cut"].concat(),
      ),
      ("d.ogf", model("#include \"lost.ltx\"\n")),
      ("e e.ogf", model(VEST)),
      ("e_e.ogf", model(VEST)),
    ],
  );
  let notes: Vec<String> = list_notes(&import);

  assert_eq!(notes.len(), 4, "{notes:#?}");
  assert_eq!(
    [&notes[0], &notes[3]],
    [
      "[a] bones_protection_sect: names [lost], which is missing, so it gives nothing",
      "[e_e]: takes the same name as [e e], so it gives the same",
    ]
  );
  assert!(
    notes[1].starts_with("[b]: has user data that does not read"),
    "{}",
    notes[1]
  );
  assert!(notes[2].starts_with("[c]: does not read as a model"), "{}", notes[2]);
}
