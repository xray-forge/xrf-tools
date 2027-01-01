use xrf_error::XrfResult;
use xrf_game_contract::Hit;

use crate::handler::game_read_api::GameReadApi;
use crate::handler::handler_answer::HandlerAnswer;

/// Handler called before a creature takes a hit. It may change the hit in place or refuse it, and only reads the game.
pub type BeforeHitHandler = dyn Fn(&mut GameReadApi<'_, '_>, &mut Hit) -> XrfResult<HandlerAnswer> + Send + Sync;
