use xrf_game_config::ConfigFile;

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

#[test]
fn writes_the_types_that_xray_has_in_code_for_any_tree() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", "").expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");

  assert!(import.issues.is_empty(), "{:?}", import.issues);
  assert_eq!(
    import
      .files
      .iter()
      .find(|file| file.path == "game/damage_types.ltx")
      .map(|file| file.text.replace("\r\n", "\n"))
      .as_deref(),
    Some(
      "[damage_type.burn]\norder = 10\narmor = flat\narmor_share = 0.1\nis_bone_scaled = true\npush.rule = shot\n\
       push.creature_shove = 3\npush.knockdown = 3\n\n\
       [damage_type.shock]\norder = 20\narmor = flat\narmor_share = 0.1\nstops_player = true\npush.rule = shot\n\
       push.creature_shove = 3\npush.knockdown = 3\n\n\
       [damage_type.chemical]\norder = 30\narmor = flat\narmor_share = 0.1\npush.rule = shot\n\
       push.creature_shove = 3\npush.knockdown = 3\n\n\
       [damage_type.radiation]\norder = 40\narmor = flat\narmor_share = 0.1\ntakes_health = false\n\
       takes_stamina = false\nfills = radiation\npush.rule = shot\npush.creature_shove = 3\npush.knockdown = 3\n\n\
       [damage_type.psychic]\norder = 50\narmor = flat\narmor_share = 0.1\npush.rule = shot\n\
       push.creature_shove = 3\npush.knockdown = 3\n\n\
       [damage_type.cut]\norder = 60\narmor = flat\nis_bone_scaled = true\nopens_wound = true\n\
       stops_player = true\npush.rule = blow\npush.player_shove = 0.5\npush.creature_shove = 3\n\
       push.knockdown = 3\n\n\
       [damage_type.bullet]\norder = 70\narmor = plates\nis_bone_scaled = true\nopens_wound = true\n\
       push.rule = shot\npush.creature_shove = 3\npush.knockdown = 3\n\n\
       [damage_type.impact]\norder = 80\narmor = flat\nstops_player = true\npush.rule = shot\n\
       push.creature_shove = 3\npush.knockdown = 3\n\n\
       [damage_type.explosion]\norder = 90\narmor = flat\nopens_wound = true\npush.rule = blast\npush.shove = 0.5\n"
    )
  );
}
