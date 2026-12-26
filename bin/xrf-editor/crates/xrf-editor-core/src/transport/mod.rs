//! Loopback HTTP server for bulk bytes, so a large response never blocks the window's thread.
//!
//! Tauri answers IPC calls on the thread that pumps the window's messages, and an archive or texture can be hundreds of
//! megabytes. Commands that return bytes are therefore routes here, which the page fetches with the token from
//! `transport|get_endpoint`.

mod transport_endpoint;
mod transport_error;
mod transport_origins;
mod transport_response;
mod transport_route;
mod transport_routes;
mod transport_server;
mod transport_token;

pub use transport_endpoint::TransportEndpoint;
pub(crate) use transport_error::TransportError;
pub(crate) use transport_origins::TransportOrigins;
pub use transport_response::TransportResponse;
pub use transport_route::TransportRoute;
pub use transport_routes::TransportRoutes;
pub use transport_server::TransportServer;
pub(crate) use transport_token::TransportToken;

#[cfg(test)]
mod tests;
