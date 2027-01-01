use crate::descriptor::XrayBumpNaming;

const BASE: &str = "act\\act_stalker";
const BUMP: &str = "act\\act_stalker_bump";
const COMPANION: &str = "act\\act_stalker_bump#";

#[test]
fn a_companion_is_the_bump_name_with_the_suffix_the_renderer_appends() {
  assert_eq!(XrayBumpNaming::bump_of(BASE), BUMP, "expect the generator's own naming");
  assert_eq!(XrayBumpNaming::companion_of(BUMP), COMPANION);
  assert!(XrayBumpNaming::is_companion(COMPANION) && !XrayBumpNaming::is_companion(BUMP));
  assert!(XrayBumpNaming::is_conventional_bump(BUMP) && !XrayBumpNaming::is_conventional_bump(BASE));
  assert!(
    XrayBumpNaming::carries_marker(COMPANION) && XrayBumpNaming::carries_marker("ston\\my_bumpmap"),
    "the renderer tests a substring, so the marker can sit anywhere"
  );
}
