use std::path::PathBuf;
use std::sync::Arc;

use serde_json::json;
use tauri::ipc::{Channel, InvokeResponseBody};
use uuid::Uuid;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::JobRegistry;
use xrf_job::{ExecutionRequest, JobHandle, JobOutcome};
use xrf_testing::GeneratedResources;

use crate::conversion::SpawnConversion;
use crate::request::SpawnConvertRequest;
use crate::tests::synthetic_spawn;

fn request(case: &str) -> SpawnConvertRequest {
  let directory: PathBuf = GeneratedResources::path(&format!("spawn/conversion/{case}"));

  // Emptied, as an output an earlier run left would refuse an unforced conversion.
  let _ = xrf_fs::remove_dir_all(&directory);

  xrf_fs::create_dir_all(&directory).expect("scratch directory");

  SpawnConvertRequest {
    source: directory.join("source.spawn"),
    destination: directory.join("output"),
    is_forced: false,
  }
}

#[test]
fn pack_and_unpack_share_one_lease_until_work_finishes() {
  let registry: Arc<JobRegistry> = Arc::new(JobRegistry::new());
  let request: SpawnConvertRequest = request("lease");

  for first in [SpawnConversion::Pack, SpawnConversion::Unpack] {
    let (job, registration) = registry
      .register_fixture(first.start(&request, Uuid::new_v4(), Channel::new(|_| Ok(()))))
      .expect("first conversion registers");

    job.cancel();

    for second in [SpawnConversion::Pack, SpawnConversion::Unpack] {
      assert!(
        registry
          .register_fixture(second.start(&request, Uuid::new_v4(), Channel::new(|_| Ok(()))))
          .is_err()
      );
    }

    drop(registration);
  }
}

#[test]
fn cancellation_before_reading_preserves_existing_output() {
  let request: SpawnConvertRequest = request("cancelled");

  xrf_fs::write(&request.destination, b"existing output").expect("existing destination");

  let job: JobHandle = JobHandle::inert();

  job.cancel();

  for operation in [SpawnConversion::Pack, SpawnConversion::Unpack] {
    assert_eq!(
      operation
        .convert(&request, &job, &AssetMountState::new())
        .expect("cancelled before missing source is read")
        .outcome,
      JobOutcome::Cancelled
    );
  }

  assert_eq!(xrf_fs::read(&request.destination).unwrap(), b"existing output");
}

#[test]
fn failure_is_retained_and_releases_the_conversion_lease() {
  let registry: Arc<JobRegistry> = Arc::new(JobRegistry::new());
  let execution: ExecutionState = ExecutionState::new(ExecutionRequest::Auto).expect("execution pool");
  let request: SpawnConvertRequest = request("failure");

  for operation in [SpawnConversion::Pack, SpawnConversion::Unpack] {
    let id: Uuid = Uuid::new_v4();
    let outcome = tauri::async_runtime::block_on(operation.run(
      &execution,
      &registry,
      &AssetMountState::new(),
      request.clone(),
      id,
      Channel::new(|_| Ok(())),
    ));

    assert!(outcome.is_err());

    let listed = registry
      .list()
      .into_iter()
      .find(|job| job.id == id)
      .expect("retained job");

    assert_eq!(serde_json::to_value(listed.outcome).unwrap(), json!("failed"));
    assert!(listed.error.is_some());
    assert_eq!(listed.request, Some(serde_json::to_value(&request).unwrap()));
  }
}

#[test]
fn conversions_round_trip_and_retain_the_output() {
  let request: SpawnConvertRequest = request("round_trip");

  synthetic_spawn()
    .write_to_path(&request.source)
    .expect("write synthetic spawn");

  let registry: Arc<JobRegistry> = Arc::new(JobRegistry::new());
  let execution: ExecutionState = ExecutionState::new(ExecutionRequest::Auto).expect("execution pool");
  let assets: AssetMountState = AssetMountState::new();
  let unpacked = tauri::async_runtime::block_on(SpawnConversion::Unpack.run(
    &execution,
    &registry,
    &assets,
    request.clone(),
    Uuid::new_v4(),
    Channel::new(|_| Ok(())),
  ))
  .expect("unpack job");
  let packed = tauri::async_runtime::block_on(SpawnConversion::Pack.run(
    &execution,
    &registry,
    &assets,
    SpawnConvertRequest {
      source: unpacked.destination,
      destination: request.source.with_extension("repacked"),
      is_forced: false,
    },
    Uuid::new_v4(),
    Channel::new(|_| Ok(())),
  ))
  .expect("pack job");

  assert_eq!(packed.outcome, JobOutcome::Completed);
  assert_eq!(
    xrf_fs::read(&request.source).unwrap(),
    xrf_fs::read(&packed.destination).unwrap()
  );
  assert!(
    registry
      .list()
      .iter()
      .all(|job| serde_json::to_value(job.outcome).unwrap() == json!("completed"))
  );
  assert!(registry.list().iter().all(|job| job.result.is_some()));
}

#[test]
fn an_output_already_there_is_refused_before_reading_unless_forced() {
  let request: SpawnConvertRequest = request("refusal");
  let existing: PathBuf = request.destination.join("stale");

  xrf_fs::create_dir_all(&request.destination).expect("existing destination");
  xrf_fs::write(&existing, b"existing output").expect("existing file");

  // Named in another case, as the game and Windows read names regardless of it; the source is never read.
  let refused: SpawnConvertRequest = SpawnConvertRequest {
    destination: request.destination.with_file_name("OUTPUT"),
    ..request.clone()
  };

  let assets: AssetMountState = AssetMountState::new();

  for operation in [SpawnConversion::Pack, SpawnConversion::Unpack] {
    let error: String = operation
      .convert(&refused, &JobHandle::inert(), &assets)
      .expect_err("unforced, an output already there is refused");

    assert!(error.contains("force it to replace them"), "{operation:?}: {error}");
    assert_eq!(xrf_fs::read(&existing).unwrap(), b"existing output", "{operation:?}");
  }

  synthetic_spawn().write_to_path(&request.source).expect("packed source");

  let unpacked = SpawnConversion::Unpack
    .convert(
      &SpawnConvertRequest {
        is_forced: true,
        ..request
      },
      &JobHandle::inert(),
      &assets,
    )
    .expect("forced, the output is written over");

  assert_eq!(unpacked.outcome, JobOutcome::Completed);
}

#[test]
fn cancellation_during_reading_stops_before_output_but_writing_finishes() {
  let execution: ExecutionState = ExecutionState::new(ExecutionRequest::Auto).expect("execution pool");

  for phase in ["read", "write"] {
    for operation in [SpawnConversion::Pack, SpawnConversion::Unpack] {
      let mut request: SpawnConvertRequest = request(&format!("cancel_{phase}_{operation:?}"));

      match operation {
        SpawnConversion::Pack => {
          request.source.set_extension("chunks");
          synthetic_spawn()
            .export_to_path(&request.source)
            .expect("unpacked source");
        }
        SpawnConversion::Unpack => synthetic_spawn().write_to_path(&request.source).expect("packed source"),
      }

      let registry: Arc<JobRegistry> = Arc::new(JobRegistry::new());
      let cancelling = Arc::downgrade(&registry);
      let id: Uuid = Uuid::new_v4();
      let progress = Channel::new(move |body| {
        if let InvokeResponseBody::Json(body) = body {
          let value: serde_json::Value = serde_json::from_str(&body).expect("progress");

          if value["scopes"][0]["id"] == phase {
            cancelling.upgrade().expect("live registry").cancel(id);
          }
        }

        Ok(())
      });
      let result = tauri::async_runtime::block_on(operation.run(
        &execution,
        &registry,
        &AssetMountState::new(),
        request.clone(),
        id,
        progress,
      ))
      .expect("conversion result");

      assert_eq!(result.outcome == JobOutcome::Cancelled, phase == "read");
      assert_eq!(request.destination.exists(), phase == "write");
      assert_eq!(
        serde_json::to_value(registry.list()[0].outcome).unwrap(),
        json!(if phase == "read" { "cancelled" } else { "completed" })
      );
    }
  }
}
