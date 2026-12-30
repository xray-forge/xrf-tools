mod empty_viewport;
mod fixtures;
mod kept_pipelines;
mod late_pipelines;
mod loss_backoff;
mod lost_gpu;
// Only Direct3D 12 refuses a new device beside a lost one.
#[cfg(windows)]
mod render_device_state;
mod render_queue;
mod retry_backoff;
mod running_gpu;
mod skeleton_feedback;
mod standing_failure;
mod starting_gpu;
mod unpresented_latency;
mod unseen_windows;
