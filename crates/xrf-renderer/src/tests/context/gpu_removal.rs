use crate::context::gpu_removal::GpuRemoval;

#[test]
fn describes_a_removal_by_its_reason_and_code() {
  assert_eq!(
    GpuRemoval::describe_code(0x887A_0006),
    "the GPU hung on the application's commands (0x887A0006)"
  );
  assert_eq!(
    GpuRemoval::describe_code(0x8000_4005),
    "the driver gives no known reason (0x80004005)"
  );
}
