use crate::panel::devtools_held_input::DevtoolsHeldInput;

#[test]
fn shows_what_a_control_held_in_the_last_build_to_that_control_alone_until_it_lets_go() {
  let mut held: DevtoolsHeldInput<f32> = DevtoolsHeldInput::default();

  held.begin_build();
  held.hold("view.fov", 75.0);

  assert_eq!(held.get("view.fov"), None, "held in this build, it shows in the next");

  held.begin_build();

  assert_eq!(held.get("view.fov"), Some(&75.0));
  assert_eq!(held.get("view.far"), None);

  held.begin_build();

  assert_eq!(held.get("view.fov"), None, "a build that does not hold it lets it go");
}
