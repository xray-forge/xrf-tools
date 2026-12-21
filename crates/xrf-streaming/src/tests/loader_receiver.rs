use crate::LoaderReceiver;

#[test]
fn takes_an_answer_once_and_waits_for_none_after() {
  let (sender, receiver) = LoaderReceiver::channel();
  let mut pending: Option<LoaderReceiver<u32>> = Some(receiver);

  assert_eq!(LoaderReceiver::take_answer(&mut pending, "test"), None);
  assert!(pending.is_some());

  sender.send(7).unwrap();

  assert_eq!(LoaderReceiver::take_answer(&mut pending, "test"), Some(7));
  assert!(pending.is_none());
}

#[test]
fn ends_the_wait_for_a_loader_gone_without_answering() {
  let (sender, receiver) = LoaderReceiver::<u32>::channel();
  let mut pending: Option<LoaderReceiver<u32>> = Some(receiver);

  drop(sender);

  assert_eq!(LoaderReceiver::take_answer(&mut pending, "test"), None);
  assert!(pending.is_none());
}
