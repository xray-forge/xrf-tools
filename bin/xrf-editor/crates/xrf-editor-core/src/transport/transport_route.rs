use std::pin::Pin;
use std::sync::Arc;

use bytes::Bytes;
use serde::de::DeserializeOwned;

use crate::tauri_result::TauriResult;
use crate::transport::{TransportError, TransportResponse};

/// Pending answer of a route.
type TransportFuture = Pin<Box<dyn Future<Output = Result<TransportResponse, TransportError>> + Send>>;

/// Handler of a route that takes its arguments as an unparsed JSON body.
type TransportHandler<C> = Arc<dyn Fn(C, Bytes) -> TransportFuture + Send + Sync>;

/// Route at `<plugin>/<name>`, which takes JSON arguments and returns bytes.
pub struct TransportRoute<C> {
  path: String,
  handler: TransportHandler<C>,
}

impl<C: Send + 'static> TransportRoute<C> {
  /// Creates a route over a typed handler. The JSON body is deserialized into `Q` first.
  pub fn new<Q, F, A>(plugin: &str, name: &str, handler: F) -> Self
  where
    Q: DeserializeOwned + Send + 'static,
    F: Fn(C, Q) -> A + Send + Sync + 'static,
    A: Future<Output = TauriResult<TransportResponse>> + Send + 'static,
  {
    let path: String = format!("{plugin}/{name}");
    let described: String = path.clone();
    let handler: Arc<F> = Arc::new(handler);

    Self {
      path,
      handler: Arc::new(move |context: C, body: Bytes| -> TransportFuture {
        let handler: Arc<F> = Arc::clone(&handler);
        let described: String = described.clone();

        Box::pin(async move {
          let request: Q = serde_json::from_slice(&body)
            .map_err(|error| TransportError::BadRequest(format!("Arguments of '{described}' do not read: {error}")))?;

          handler(context, request).await.map_err(TransportError::Failed)
        })
      }),
    }
  }

  pub(crate) fn get_path(&self) -> &str {
    &self.path
  }

  pub(crate) fn call(&self, context: C, body: Bytes) -> TransportFuture {
    (self.handler)(context, body)
  }
}
