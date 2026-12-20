//! What the renderer's and the world's loaders read on: the workers and their pool, the queue that hands loads to it by
//! class, the graph that holds a load until the loads it takes as inputs settled, and the channels loaders answer by.

pub(crate) mod dispatch;
pub(crate) mod graph;
pub(crate) mod loader_answer;
pub(crate) mod loader_receiver;
pub(crate) mod render_workers;
