use std::io::{Cursor, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::task::{Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

use crate::endpoint::game_endpoint::GameEndpoint;
use crate::endpoint::game_endpoint_inbox::GameEndpointInbox;
use crate::endpoint::game_endpoint_message::GameEndpointMessage;
use crate::wire::game_capture_mode::GameCaptureMode;
use crate::wire::game_read_subject::GameReadSubject;
use crate::wire::game_request::GameRequest;
use crate::wire::game_request_kind::GameRequestKind;

/// Counts the wakes it is asked for.
#[derive(Default)]
struct CountingWake(AtomicU32);

impl Wake for CountingWake {
  fn wake(self: Arc<Self>) {
    self.wake_by_ref();
  }

  fn wake_by_ref(self: &Arc<Self>) {
    self.0.fetch_add(1, Ordering::AcqRel);
  }
}

#[test]
fn reads_each_request_skips_what_is_none_and_says_its_input_ended_waking_the_game_to_each() {
  let (sender, receiver) = mpsc::channel::<GameEndpointMessage>();
  let wakes: Arc<CountingWake> = Arc::new(CountingWake::default());
  let inbox: GameEndpointInbox = GameEndpointInbox {
    sender,
    waker: Waker::from(Arc::clone(&wakes)),
  };
  let input: Cursor<&str> = Cursor::new(
    "{\"id\":\"1\",\"kind\":\"read\",\"what\":\"status\"}\nnonsense\n\n{\"id\":\"2\",\"kind\":\"capture\"}\n",
  );

  GameEndpoint::read_requests(input, &inbox);

  let messages: Vec<GameEndpointMessage> = receiver.try_iter().collect();

  assert_eq!(
    messages,
    vec![
      GameEndpointMessage::Request(GameRequest {
        id: String::from("1"),
        kind: GameRequestKind::Read {
          subject: GameReadSubject::Status,
        },
      }),
      GameEndpointMessage::Request(GameRequest {
        id: String::from("2"),
        kind: GameRequestKind::Capture {
          mode: GameCaptureMode::Tools,
        },
      }),
      GameEndpointMessage::Ended,
    ]
  );
  // One wake a message handed over, none for a line that held none.
  assert_eq!(wakes.0.load(Ordering::Acquire), 3);
}

#[test]
fn stops_reading_and_wakes_nobody_once_the_game_takes_no_more_requests() {
  let (sender, receiver) = mpsc::channel::<GameEndpointMessage>();
  let wakes: Arc<CountingWake> = Arc::new(CountingWake::default());
  let inbox: GameEndpointInbox = GameEndpointInbox {
    sender,
    waker: Waker::from(Arc::clone(&wakes)),
  };

  drop(receiver);

  assert!(!GameEndpoint::forward_requests(
    Cursor::new("{\"id\":\"1\",\"kind\":\"capture\"}\n"),
    &inbox
  ));
  assert_eq!(wakes.0.load(Ordering::Acquire), 0);
}

/// A connected pair of loopback streams: the client's and the server's ends.
fn connect_pair() -> (TcpStream, TcpStream) {
  let listener: TcpListener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("listening");
  let client: TcpStream = TcpStream::connect(listener.local_addr().expect("an address")).expect("connected");
  let (server, _) = listener.accept().expect("accepted");

  (client, server)
}

#[test]
fn gives_a_trickled_token_line_one_deadline_and_reads_a_whole_one_alone() {
  let (mut client, mut server) = connect_pair();

  writeln!(client, "token\n{{\"id\":\"1\",\"kind\":\"capture\"}}").expect("written");
  assert_eq!(
    GameEndpoint::read_token(&mut server, Duration::from_secs(5)).as_deref(),
    Some("token"),
    "the token and nothing of the line after it"
  );

  // A byte sent every 50 ms would hold a wait timed a read at a time for good; the whole line has one deadline.
  let (mut client, mut server) = connect_pair();
  let trickle = thread::spawn(move || {
    for _ in 0..40 {
      if client.write_all(b"a").and_then(|()| client.flush()).is_err() {
        return;
      }

      thread::sleep(Duration::from_millis(50));
    }
  });
  let started: Instant = Instant::now();

  assert_eq!(GameEndpoint::read_token(&mut server, Duration::from_millis(300)), None);
  assert!(started.elapsed() < Duration::from_secs(1), "{:?}", started.elapsed());
  drop(server);
  trickle.join().expect("trickled");

  // A line past the longest token is refused without waiting for its end.
  let (mut client, mut server) = connect_pair();

  client.write_all(&[b'a'; 100]).expect("written");
  assert_eq!(GameEndpoint::read_token(&mut server, Duration::from_secs(5)), None);
}
