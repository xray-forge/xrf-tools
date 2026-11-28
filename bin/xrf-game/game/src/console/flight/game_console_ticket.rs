/// Which console line an answer belongs to, handed to whoever entered it so it can take its own answer later.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameConsoleTicket(pub u64);
