use xrf_reflex::ReflexSleepMode;
use xrf_testing::TestSkip;

use crate::context::gpu_context::GpuContext;
use crate::frame::timing::pacing::reflex_pacer::ReflexPacer;
use crate::tests::support::test_context::{create_own_test_context, create_test_context};
use crate::tests::support::test_process::{VALIDATION, run_in_own_process};

fn start_pacer(context: &GpuContext) -> ReflexPacer {
  let mut pacer: ReflexPacer = ReflexPacer::default();

  pacer.drive(
    &context.device,
    None,
    Some(ReflexSleepMode {
      is_low_latency: true,
      is_boost: false,
    }),
  );

  pacer
}

// The tests' shared device would keep Direct3D 12 loaded, so the pacer gets a process of its own.
#[test]
fn a_paced_gpu_is_released_before_and_after_its_pacer() {
  let Some(context) = create_test_context("to pace") else {
    return;
  };
  let mut pacer: ReflexPacer = start_pacer(&context);

  if !pacer.is_pacing() {
    return TestSkip::report("no NVIDIA Reflex");
  }

  // Resets the driver's mode on the device the tests share.
  pacer.drive(&context.device, None, None);

  run_in_own_process(
    concat!(module_path!(), "::releases_the_only_gpu_of_its_process_in_either_order"),
    &VALIDATION,
  );
}

#[test]
#[ignore = "run in its own process by `a_paced_gpu_is_released_before_and_after_its_pacer`"]
fn releases_the_only_gpu_of_its_process_in_either_order() {
  for is_gpu_first in [false, true] {
    let context: GpuContext = create_own_test_context("to pace").expect("the GPU the parent test found");
    let pacer: ReflexPacer = start_pacer(&context);

    assert!(pacer.is_pacing());

    if is_gpu_first {
      drop(context);
      drop(pacer);
    } else {
      drop(pacer);
      drop(context);
    }
  }
}
