use crate::channel::tick_channel::TickChannel;

/// A writing phase, whose value alone lends its channels for writing.
struct Writer;

#[test]
fn hands_what_its_writer_wrote_to_readers_until_taken() {
  let mut channel: TickChannel<u32, Writer> = TickChannel::default();

  channel.write(&Writer).extend([3, 1, 2]);

  assert_eq!(channel.get(), [3, 1, 2]);
  assert_eq!(channel.take(), vec![3, 1, 2]);
  assert!(channel.is_empty());
}

#[test]
fn starts_a_tick_empty_once_cleared() {
  let mut channel: TickChannel<u32, Writer> = TickChannel::default();

  channel.write(&Writer).push(7);
  channel.clear();

  assert!(channel.get().is_empty());
}
