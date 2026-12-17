use crate::tracer::walk_stack::WalkStack;

#[test]
fn gives_back_the_last_one_added_first_past_what_it_holds_in_place() {
  let mut stack: WalkStack<usize> = WalkStack::new(0);

  for value in 1..200 {
    stack.push(value);
  }

  for value in (100..200).rev() {
    assert_eq!(stack.pop(), Some(value));
  }

  stack.push(7);
  assert_eq!(stack.pop(), Some(7));

  for value in (0..100).rev() {
    assert_eq!(stack.pop(), Some(value));
  }

  assert_eq!(stack.pop(), None);
}
