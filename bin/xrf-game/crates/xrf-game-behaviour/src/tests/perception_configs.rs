use xrf_game_config::ConfigFile;

use crate::perception::perception_configs::PerceptionConfigs;

#[test]
fn reads_how_many_hits_each_section_remembers_one_where_it_names_none() {
  let configs: PerceptionConfigs = PerceptionConfigs::read(
    &ConfigFile::parse(
      "system.ltx",
      "[stalker]\nDynamicHitCount = 32\n[deaf]\nDynamicHitCount = 0\n\
       [broken]\nDynamicHitCount = many\n[boar]\nclass = SM_BOARW\n",
    )
    .expect("the configs"),
  );

  for (section, hits) in [("stalker", 32), ("deaf", 0), ("broken", 1), ("boar", 1), ("unknown", 1)] {
    assert_eq!(configs.get(section).hits, hits, "{section}");
  }
}
