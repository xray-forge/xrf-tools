use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::task::{Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;
use xrf_game_wire::{
  GameAttach, GameCaptureMode, GameDescribeResult, GameDescription, GameErrorCode, GameLine, GameRequest,
  GameRequestKind, GameResponse,
};
use xrf_testing::GeneratedResources;

use crate::game_endpoint::GameEndpoint;
use crate::game_endpoint_inbox::GameEndpointInbox;
use crate::game_endpoint_message::GameEndpointMessage;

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
    "{\"id\":\"1\",\"kind\":\"read\",\"name\":\"status\",\"values\":{}}\n\
     nonsense\n\n{\"id\":\"2\",\"kind\":\"capture\"}\n",
  );

  GameEndpoint::read_requests(input, &inbox);

  let messages: Vec<GameEndpointMessage> = receiver.try_iter().collect();

  assert_eq!(
    messages,
    vec![
      GameEndpointMessage::Request(GameRequest {
        id: String::from("1"),
        kind: GameRequestKind::Read {
          name: String::from("status"),
          values: json!({}),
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
  // One wake per delivered message, none for a line that held none.
  assert_eq!(wakes.0.load(Ordering::Acquire), 3);
}

#[test]
fn answers_a_line_with_an_id_but_no_request_it_reads_and_skips_one_without_an_id() {
  let (sender, receiver) = mpsc::channel::<GameEndpointMessage>();
  let inbox: GameEndpointInbox = GameEndpointInbox {
    sender,
    waker: Waker::noop().clone(),
  };
  let input: Cursor<&str> = Cursor::new(
    "{\"id\":\"7d6818fc-1\",\"kind\":\"pose\",\"position\":[1,2,3]}\n{\"kind\":\"pose\"}\n{\"id\":\"2\",\"kind\":\"quit\"}\n",
  );

  assert!(GameEndpoint::forward_requests(input, &inbox));

  let messages: Vec<GameEndpointMessage> = receiver.try_iter().collect();
  let [
    GameEndpointMessage::Unreadable(refusal),
    GameEndpointMessage::Request(quit),
  ] = messages.as_slice()
  else {
    panic!("the refusal and the request after it, the line without an id skipped: {messages:?}");
  };

  assert_eq!(quit.kind, GameRequestKind::Quit);
  assert_eq!(refusal.id, "7d6818fc-1");
  assert_eq!(refusal.code, Some(GameErrorCode::UnreadableRequest));
  assert!(
    refusal
      .error
      .as_deref()
      .is_some_and(|error| error.starts_with("a 'pose' request is not one this game takes: unknown variant `pose`")),
    "{refusal:?}"
  );
}

#[test]
fn answers_the_refusal_of_an_unreadable_line_to_its_driver() {
  let directory: PathBuf = GeneratedResources::path("game/endpoint-unreadable");
  let mut endpoint: GameEndpoint = GameEndpoint::listen(
    &directory,
    GameDescribeResult {
      description: GameDescription::default(),
      is_development: false,
    },
    Waker::noop().clone(),
  )
  .expect("listening");
  let attach: GameAttach =
    serde_json::from_slice(&xrf_fs::read(directory.join(GameAttach::FILE_NAME)).expect("the attach file"))
      .expect("read");

  assert!(!attach.is_development, "the attach file tells the run's level");
  let mut bridge: TcpStream = TcpStream::connect((Ipv4Addr::LOCALHOST, attach.port)).expect("connected");

  writeln!(bridge, "{}\n{{\"id\":\"9\",\"kind\":\"pose\"}}", attach.token).expect("written");

  let deadline: Instant = Instant::now() + Duration::from_secs(20);
  let refusal: GameResponse = loop {
    match endpoint.take_message() {
      Some(GameEndpointMessage::Unreadable(refusal)) => break refusal,
      Some(other) => panic!("no other message: {other:?}"),
      None if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
      None => panic!("the line was not taken"),
    }
  };

  endpoint.answer(&refusal);
  bridge
    .set_read_timeout(Some(Duration::from_secs(20)))
    .expect("a timeout");

  let mut answer: String = String::new();

  BufReader::new(&bridge).read_line(&mut answer).expect("an answer");
  assert_eq!(
    GameLine::parse(&answer),
    Some(GameLine::Response(GameResponse::fail_unreadable(
      "9",
      "a 'pose' request is not one this game takes: unknown variant `pose`, expected one of `read`, `command`, \
       `describe`, `input`, `console`, `wait`, `capture`, `quit`"
    )))
  );

  drop(endpoint);

  let _ = xrf_fs::remove_dir_all(&directory);
}

#[test]
fn drops_a_silent_connection_once_its_token_wait_runs_out_and_takes_the_next() {
  let directory: PathBuf = GeneratedResources::path("game/endpoint-silent");
  let mut endpoint: GameEndpoint = GameEndpoint::listen_with_token_wait(
    &directory,
    GameDescribeResult {
      description: GameDescription::default(),
      is_development: false,
    },
    Waker::noop().clone(),
    Duration::from_millis(300),
  )
  .expect("listening");
  let attach: GameAttach =
    serde_json::from_slice(&xrf_fs::read(directory.join(GameAttach::FILE_NAME)).expect("the attach file"))
      .expect("read");
  // Kept open and silent, so only its token wait frees the listener.
  let silent: TcpStream = TcpStream::connect((Ipv4Addr::LOCALHOST, attach.port)).expect("connected");
  let mut bridge: TcpStream = TcpStream::connect((Ipv4Addr::LOCALHOST, attach.port)).expect("connected");

  writeln!(bridge, "{}\n{{\"id\":\"1\",\"kind\":\"quit\"}}", attach.token).expect("written");

  let deadline: Instant = Instant::now() + Duration::from_secs(20);
  let message: GameEndpointMessage = loop {
    match endpoint.take_message() {
      Some(message) => break message,
      None if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
      None => panic!("the silent connection still holds the listener"),
    }
  };

  assert_eq!(
    message,
    GameEndpointMessage::Request(GameRequest {
      id: String::from("1"),
      kind: GameRequestKind::Quit,
    })
  );

  drop(silent);
  drop(endpoint);

  let _ = xrf_fs::remove_dir_all(&directory);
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

  // A byte every 50 ms would extend a timeout per read forever; the whole line has one deadline.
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
