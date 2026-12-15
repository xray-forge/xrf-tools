use crate::intent::movement_action::MovementAction;
use crate::intent::movement_input_kind::MovementInputKind;
use crate::intent::movement_input_state::MovementInputState;
use crate::intent::movement_lean::MovementLean;

#[test]
fn toggles_a_lean_off_and_across_and_keeps_it_when_every_key_goes() {
  let mut input: MovementInputState = MovementInputState::default();

  input.apply(MovementInputKind::ToggleLean(MovementLean::Left));
  assert_eq!(input.get_lean(), Some(MovementLean::Left));

  input.apply(MovementInputKind::ReleaseAll);
  assert_eq!(input.get_lean(), Some(MovementLean::Left));

  input.apply(MovementInputKind::ToggleLean(MovementLean::Right));
  assert_eq!(input.get_lean(), Some(MovementLean::Right));

  input.apply(MovementInputKind::ToggleLean(MovementLean::Right));
  assert_eq!(input.get_lean(), None);
}

#[test]
fn counts_a_sprint_press_once_however_long_it_is_held() {
  let mut input: MovementInputState = MovementInputState::default();
  let sprint = |is_pressed: bool| MovementInputKind::Action {
    action: MovementAction::Sprint,
    is_pressed,
  };

  input.apply(sprint(true));
  input.apply(sprint(true));
  assert_eq!(input.get_sprint_presses(), 1);

  input.apply(sprint(false));
  input.apply(MovementInputKind::ReleaseAll);
  assert_eq!(input.get_sprint_presses(), 1);

  input.apply(sprint(true));
  assert_eq!(input.get_sprint_presses(), 2);
}
