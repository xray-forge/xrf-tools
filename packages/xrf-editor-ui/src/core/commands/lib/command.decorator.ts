import { XrfApplicationError } from "@xrf/errors";
import { Optional } from "@xrf/types";

import { IKeybindCommand } from "./command-descriptor";
import { appendKeybindCommandHandler } from "./command-metadata";

/**
 * Options of a keybind command handler.
 */
export interface IKeybindCommandHandlerOptions<T> {
  /** Returns whether the command is allowed now, given the service that owns the handler. */
  isEnabled?: (service: T) => boolean;
}

/**
 * Binds a service method to a declared keybind command for the lifetime of its container.
 *
 * @param descriptor - Declared command the method handles.
 * @param options - Guard of the handler.
 */
export function KeybindCommand<T extends object>(
  descriptor: IKeybindCommand,
  options: IKeybindCommandHandlerOptions<T> = {}
): MethodDecorator {
  return (target: object, propertyKey: string | symbol): void => {
    if (typeof propertyKey !== "string") {
      throw new XrfApplicationError(`Keybind command '${descriptor.id}' must decorate a named method.`);
    }

    appendKeybindCommandHandler(target.constructor, {
      descriptor,
      isEnabled: options.isEnabled as Optional<(service: object) => boolean>,
      methodName: propertyKey,
    });
  };
}
