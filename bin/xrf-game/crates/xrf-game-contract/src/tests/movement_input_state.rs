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
