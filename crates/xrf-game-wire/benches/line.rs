//! Cost of the wire in one exchange over the control endpoint: a request read and checked by the game, then its answer
//! written by the game and read by the bridge.

use std::hint::black_box;

use serde_json::{Value, json};
use xrf_bench::{BenchmarkId, Criterion, Throughput, bench_main};
use xrf_game_wire::{GameLine, GameRequest, GameResponse};

/// Rows of the largest answer, the most one read lists.
const ROWS: usize = 200;

/// Lists requests as the bridge writes them: the two most frequent ones and a large one.
fn list_requests() -> [(&'static str, String); 3] {
  let inputs: Vec<Value> = (0..20)
    .flat_map(|step| {
      [
        json!({ "type": "press", "key": "W" }),
        json!({ "type": "turn", "dx": step, "dy": 0.5, "ms": 100 }),
        json!({ "type": "wait", "ms": 50 }),
      ]
    })
    .collect();

  [
    (
      "read",
      json!({ "id": "a-1", "kind": "read", "name": "alife", "values": { "rows": 50 } }).to_string(),
    ),
    (
      "console",
      json!({ "id": "a-2", "kind": "console", "line": "set view.shadows.resolution 2048" }).to_string(),
    ),
    (
      "input",
      json!({ "id": "a-3", "kind": "input", "inputs": inputs }).to_string(),
    ),
  ]
}

/// Creates an answer of `rows` rows with the fields of an A-Life row.
fn create_response(rows: usize) -> GameResponse {
  let rows: Vec<Value> = (0..rows)
    .map(|row| {
      json!({
        "id": row,
        "name": format!("zat_b40_stalker_{row}"),
        "section": "sim_default_stalker_2",
        "position": [1.5, 20.25, row],
        "distance": row as f32 * 1.5,
        "isOnline": row % 2 == 0,
        "story": null,
      })
    })
    .collect();

  GameResponse::succeed("a-1", json!({ "tick": 1200, "rows": rows }))
}

fn bench_requests(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("request");

  for (name, line) in list_requests() {
    assert!(GameRequest::parse(&line).is_some_and(|request| request.kind.check().is_none()));

    group.bench_function(name, |bencher| {
      bencher.iter(|| GameRequest::parse(black_box(&line)).map(|request| request.kind.check()));
    });
  }

  group.finish();
}

fn bench_answers(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("answer");

  for rows in [1, ROWS] {
    let response: GameResponse = create_response(rows);
    let line: String = serde_json::to_string(&response).expect("the answer is written");

    assert_eq!(GameLine::parse(&line), Some(GameLine::Response(response.clone())));

    group.throughput(Throughput::Bytes(line.len() as u64));
    group.bench_with_input(BenchmarkId::new("write", rows), &response, |bencher, response| {
      bencher.iter(|| serde_json::to_string(black_box(response)));
    });
    group.bench_with_input(BenchmarkId::new("read", rows), &line, |bencher, line| {
      bencher.iter(|| GameLine::parse(black_box(line)));
    });
  }

  group.finish();
}

bench_main!(bench_requests, bench_answers);
