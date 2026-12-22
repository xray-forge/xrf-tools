mod copied_rows;
mod frame_capture;
mod frame_clock;
mod frame_encoder;
mod frame_pacer;
mod frame_statistics;
mod gpu_clock_calibration;
mod gpu_memory;
mod history;
#[cfg(debug_assertions)]
mod jitter_guard;
mod readback_pool;
mod screen_tiles;
mod time_slice_budget;
mod time_slice_queue;
mod time_slice_scheduler;
mod time_slice_turn;
mod undrawn_pacer;
