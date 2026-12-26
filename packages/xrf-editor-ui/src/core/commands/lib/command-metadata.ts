import { Nullable, Optional } from "@xrf/types";

import { IKeybindCommand } from "./command-descriptor";

/**
 * Decorated method, recorded for the class that declares it.
 */
export interface IKeybindCommandHandlerMetadata {
  readonly descriptor: IKeybindCommand;
  readonly methodName: string;
  /** Guard called with the instance that owns the handler; absent when the handler is always enabled. */
  readonly isEnabled?: (service: object) => boolean;
}

/**
 * Handlers by the constructor that declares them.
 *
 * A subclass gets its own list, so its handlers never change its parent's; lookups walk the prototype chain.
 */
const COMMAND_HANDLERS: WeakMap<object, Array<IKeybindCommandHandlerMetadata>> = new WeakMap();

/**
 * Records a decorated method for its declaring class.
 */
export function appendKeybindCommandHandler(constructor: object, metadata: IKeybindCommandHandlerMetadata): void {
  const existing: Optional<Array<IKeybindCommandHandlerMetadata>> = COMMAND_HANDLERS.get(constructor);

  if (existing) {
    existing.push(metadata);
  } else {
    COMMAND_HANDLERS.set(constructor, [metadata]);
  }
}

/**
 * Collects the handlers a class and its ancestors declare, nearest class first.
 */
function collectFromConstructor(constructor: object): Array<IKeybindCommandHandlerMetadata> {
  const collected: Array<IKeybindCommandHandlerMetadata> = [];
  const claimedMethods: Map<string, Set<string>> = new Map();

  let current: Nullable<object> = constructor;

  while (current) {
    for (const metadata of COMMAND_HANDLERS.get(current) ?? []) {
      const claimed: Set<string> = claimedMethods.get(metadata.descriptor.id) ?? new Set();

      // A redeclared handler is one method on the instance. Registering it twice would leave one registration behind
      // when the first is disposed.
      if (!claimed.has(metadata.methodName)) {
        claimed.add(metadata.methodName);
        claimedMethods.set(metadata.descriptor.id, claimed);
        collected.push(metadata);
      }
    }

    current = Object.getPrototypeOf(current) as Nullable<object>;
  }

  return collected;
}

/**
 * Collects the command handlers the class of a service instance declares or inherits.
 */
export function collectKeybindCommandHandlers(instance: object): ReadonlyArray<IKeybindCommandHandlerMetadata> {
  return collectFromConstructor(instance.constructor);
}

/**
 * Returns whether a binding token is a class with command handlers, its own or inherited.
 */
export function hasKeybindCommandHandlers(token: unknown): boolean {
  if (typeof token !== "function") {
    return false;
  }

  // This runs for every binding of every provisioned container, so it stops at the first match.
  for (let current: Nullable<object> = token; current; current = Object.getPrototypeOf(current) as Nullable<object>) {
    if (COMMAND_HANDLERS.has(current)) {
      return true;
    }
  }

  return false;
}
