use hyper::StatusCode;

/// Refusals and failures of the transport.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum TransportError {
  /// `Origin` is missing or is not the application's page.
  Forbidden,
  /// Bearer token is missing or is not this launch's.
  Unauthorized,
  NotFound,
  MethodNotAllowed,
  /// Body could not be read or is not the route's arguments.
  BadRequest(String),
  /// The route failed, with the message an IPC command would reject with.
  Failed(String),
}

impl TransportError {
  pub(crate) fn get_status(&self) -> StatusCode {
    match self {
      Self::Forbidden => StatusCode::FORBIDDEN,
      Self::Unauthorized => StatusCode::UNAUTHORIZED,
      Self::NotFound => StatusCode::NOT_FOUND,
      Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
      Self::BadRequest(_) => StatusCode::BAD_REQUEST,
      Self::Failed(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
  }

  /// Returns the message sent to the caller; for a failed route, exactly its error.
  pub(crate) fn get_message(&self) -> String {
    match self {
      Self::Forbidden => String::from("The transport serves the application's own page only"),
      Self::Unauthorized => String::from("The transport token is missing or is not this launch's"),
      Self::NotFound => String::from("No such transport route"),
      Self::MethodNotAllowed => String::from("Transport routes take POST"),
      Self::BadRequest(message) | Self::Failed(message) => message.clone(),
    }
  }
}
