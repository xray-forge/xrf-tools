import { flow } from "@wirestate/mobx";

import { runLatestFlow, runLeadingFlow } from "#/lanes";
import { TCancellablePromise } from "#/types";

/**
 * Flow decorator, with the decorated class in an inference position.
 */
type TFlowDecorator<T> = (
  target: T,
  key: PropertyKey,
  descriptor: TypedPropertyDescriptor<any>
) => TypedPropertyDescriptor<any>;

/**
 * Generator method a flow decorator wraps.
 */
type TFlowGenerator = (...args: Array<any>) => Generator<any, any, any>;

/**
 * Runs a generator method as a flow, cancelling the previous run on the same lane.
 *
 * A cancelled run never executes the lines after its pending `yield`, so it cannot publish a late result. Its `finally`
 * blocks still run and can release what it had taken.
 *
 * @param lane - Name shared by the methods that supersede each other, by default the method's own name. A `load` and a
 *   `restore` that fill the same field both name that field.
 * @returns The method decorator that wraps the generator.
 */
export function LatestFlow<T = object>(lane?: keyof T): TFlowDecorator<T> {
  return function decorateLatestFlow(
    _target: T,
    key: PropertyKey,
    descriptor: TypedPropertyDescriptor<any>
  ): TypedPropertyDescriptor<any> {
    const slot: PropertyKey = (lane as PropertyKey) ?? key;
    const runner: (...args: Array<any>) => TCancellablePromise<any> = flow(descriptor.value as TFlowGenerator);

    function runLatest(this: object, ...args: Array<any>): Promise<any> {
      return runLatestFlow(this, slot, () => runner.apply(this, args));
    }

    return toBoundDescriptor(key, runLatest);
  };
}

/**
 * Runs a generator method as a flow, joining the run already in flight on the same lane.
 *
 * Use it when every call requests the same thing, such as a view loading its chunk on mount. Use {@link LatestFlow}
 * when a newer request replaces an older one, such as another file.
 *
 * @param lane - Name shared by the methods on one lane, by default the method's own name.
 * @returns The method decorator that wraps the generator.
 */
export function LeadingFlow<T = object>(lane?: keyof T): TFlowDecorator<T> {
  return function decorateLeadingFlow(
    _target: T,
    key: PropertyKey,
    descriptor: TypedPropertyDescriptor<any>
  ): TypedPropertyDescriptor<any> {
    const slot: PropertyKey = (lane as PropertyKey) ?? key;
    const runner: (...args: Array<any>) => TCancellablePromise<any> = flow(descriptor.value as TFlowGenerator);

    function runLeading(this: object, ...args: Array<any>): Promise<any> {
      return runLeadingFlow(this, slot, () => runner.apply(this, args));
    }

    return toBoundDescriptor(key, runLeading);
  };
}

/**
 * Publishes a wrapped flow as a method bound to its instance on first read, as `action.bound` does.
 *
 * React receives these methods as callbacks, such as `onLoad={service.load}`, which would lose an unbound `this`.
 *
 * @param key - Method name being replaced.
 * @param run - Wrapped implementation to bind.
 * @returns A property descriptor that binds on first access.
 */
function toBoundDescriptor(key: PropertyKey, run: (...args: Array<any>) => Promise<any>): TypedPropertyDescriptor<any> {
  return {
    configurable: true,
    get(this: object): (...args: Array<any>) => Promise<any> {
      const bound: (...args: Array<any>) => Promise<any> = run.bind(this);

      Object.defineProperty(this, key, { configurable: true, value: bound, writable: false });

      return bound;
    },
  };
}
