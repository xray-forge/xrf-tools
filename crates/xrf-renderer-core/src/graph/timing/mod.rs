//! The GPU time of each pass, measured by the graph itself.

mod gpu_zones;
mod graph_pass_time;
mod graph_tagged_time;
mod graph_timer;
mod group_stamps;
mod pass_span;
mod pass_stamps;
mod stamp_place;
mod stamp_resolve;
mod stamped_pass;
mod timed_pass;
mod timer_slot;

pub use graph_pass_time::GraphPassTime;
pub use graph_tagged_time::GraphTaggedTime;
pub use graph_timer::GraphTimer;
pub(crate) use group_stamps::GroupStamps;
#[cfg(test)]
pub(crate) use pass_span::PassSpan;
pub(crate) use pass_stamps::PassStamps;
#[cfg(test)]
pub(crate) use stamp_place::StampPlace;
#[cfg(test)]
pub(crate) use stamped_pass::StampedPass;
pub(crate) use timed_pass::TimedPass;
