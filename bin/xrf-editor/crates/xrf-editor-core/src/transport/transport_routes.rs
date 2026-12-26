use xrf_collections::HashMap;

use crate::transport::TransportRoute;

/// Routes of the transport, by path.
pub struct TransportRoutes<C> {
  routes: HashMap<String, TransportRoute<C>>,
}

impl<C: Send + 'static> TransportRoutes<C> {
  /// Indexes `routes` by path.
  ///
  /// # Panics
  ///
  /// Panics when two routes have the same path.
  pub fn new(routes: Vec<TransportRoute<C>>) -> Self {
    let mut table: HashMap<String, TransportRoute<C>> = HashMap::with_capacity(routes.len());

    for route in routes {
      let path: String = route.get_path().to_string();

      assert!(
        table.insert(path.clone(), route).is_none(),
        "Transport route '{path}' is declared twice"
      );
    }

    Self { routes: table }
  }

  /// Returns the route at a request's path, with or without its leading slash.
  pub fn get(&self, path: &str) -> Option<&TransportRoute<C>> {
    self.routes.get(path.strip_prefix('/').unwrap_or(path))
  }

  /// Returns the number of routes.
  pub fn len(&self) -> usize {
    self.routes.len()
  }

  pub fn is_empty(&self) -> bool {
    self.routes.is_empty()
  }
}
