use crate::thread::loop_answer::LoopAnswer;
use crate::thread::loop_error::LoopError;

/// Reply to a command sent for an answer: the answer of the tick that took it, or why no tick will.
pub type LoopReply<R> = Result<LoopAnswer<R>, LoopError>;
