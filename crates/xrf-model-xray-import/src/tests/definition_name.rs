use crate::definition::definition_name::DefinitionName;

#[test]
fn names_a_file_by_its_place_and_never_ends_before_a_part() {
  assert_eq!(
    DefinitionName::of_path("meshes\\actors\\Stalker_Animation\\walk.glb"),
    "actors.stalker_animation.walk"
  );
  assert_eq!(
    DefinitionName::of_path("dynamics/weapons/wpn_ak74"),
    "dynamics.weapons.wpn_ak74"
  );
  assert_eq!(
    DefinitionName::of_path("meshes\\my mod\\clips\\a.b.ogf"),
    "my_mod.clips_.a_b"
  );
}

#[test]
fn keeps_names_apart_that_only_differ_in_what_is_replaced() {
  assert_eq!(
    DefinitionName::clean_all(&["run 1", "run_1", "Run!1", "run_1_2", "$editor", "RUN 1"]),
    ["run_1_3", "run_1", "run_1_4", "run_1_2", "_editor", "run_1_3"]
  );
}

#[test]
fn never_makes_a_name_that_is_a_number() {
  assert_eq!(DefinitionName::clean_all(&["11", "_11", "1a"]), ["_11_2", "_11", "1a"]);
}
