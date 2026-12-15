//! The transport rule: no crate of a tier below the tools names a transport crate, the control endpoint's connection
//! format, by normal, dev and build edges alike; the game keeps its own facts and tools or the root map them to it.

mod crate_graph_transport;
mod game_transport_rule;
mod transport_edge;
