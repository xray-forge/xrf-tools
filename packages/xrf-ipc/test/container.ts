import { Binding, Container, EventsPlugin, ServiceToken } from "@wirestate/core";
import { ObservablePlugin } from "@wirestate/mobx";

/**
 * Creates a container with the event and observable plugins the session services need.
 *
 * @param bindings - Services to register.
 */
export function mockContainer(bindings: Array<Binding> = []): Container {
  return new Container({ bindings, plugins: [new EventsPlugin(), new ObservablePlugin()] });
}

/**
 * Resolves a service from a new container without provisioning it, so its `@OnProvision` does not run.
 *
 * @param token - Service token to resolve.
 * @param bindings - Other bindings the service needs.
 * @returns The service and its container.
 */
export function mockInjectedService<T>(
  token: ServiceToken<T>,
  bindings: Array<Binding> = []
): { service: T; container: Container } {
  const container: Container = mockContainer([...bindings, token as Binding]);

  return { container, service: container.get(token) };
}
