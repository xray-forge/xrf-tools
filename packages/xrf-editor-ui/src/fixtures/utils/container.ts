import { Binding, Container, ServiceToken } from "@wirestate/core";
import { SESSION_TOOL, SessionScopeService } from "@xrf/ipc/session";

import { AssetService } from "@/core/assets/services";
import { createContainerPlugins, ROOT_BINDINGS } from "@/core/container";

export interface IInjectedServiceMockDescriptor<T> {
  service: T;
  container: Container;
}

/**
 * Creates a container with the application's root services and plugins.
 *
 * @param bindings - Extra services; one with a root binding's token replaces it.
 */
export function mockContainer(bindings: Array<Binding> = []): Container {
  const tokens: Set<unknown> = new Set(bindings.map(toBindingToken));
  const roots: Array<Binding> = ROOT_BINDINGS.filter((it: Binding) => !tokens.has(toBindingToken(it)));

  return new Container({ bindings: [...roots, ...bindings], plugins: createContainerPlugins() });
}

/**
 * Returns the bindings a tool's container adds over the root: the tool's id and its own session scope.
 */
export function mockToolScope(tool: string): Array<Binding> {
  return [{ token: SESSION_TOOL, value: tool }, SessionScopeService];
}

/**
 * Creates a service through a container, since `inject()` throws outside an injection context.
 *
 * The container is not provisioned, so `@OnProvision` does not run and the service has sent no backend request.
 *
 * @param token - Service to create.
 * @param bindings - Extra bindings to register.
 * @returns The service and its container.
 */
export function mockInjectedService<T>(
  token: ServiceToken<T>,
  bindings: Array<Binding> = []
): IInjectedServiceMockDescriptor<T> {
  const container: Container = mockContainer([AssetService, ...bindings, token as Binding]);

  return {
    container,
    service: container.get(token),
  };
}

function toBindingToken(binding: Binding): unknown {
  return typeof binding === "function" ? binding : binding.token;
}
