import { TFlow } from "#/types";

/**
 * Awaits several promises at once inside a flow, as `Promise.all` does, keeping each one's type.
 *
 * The flow suspends once, so a cancellation lands before all of them or after all of them. Use it for independent reads
 * instead of a chain of {@link call}s.
 *
 * @param promises - Promises to await together.
 * @returns Their resolved values, as a tuple in the same order.
 */
export function* all<T extends ReadonlyArray<unknown>>(
  promises: readonly [...T]
): TFlow<{ -readonly [K in keyof T]: Awaited<T[K]> }> {
  return yield* call(Promise.all(promises));
}

/**
 * Awaits a promise inside a flow, keeping its type.
 *
 * A bare `yield` is typed `any`. Delegating with `const value: TValue = yield* call(readValue(name))` is checked as the
 * matching `await` would be.
 *
 * @param promise - Promise to await inside the flow.
 * @returns The resolved value.
 */
export function* call<T>(promise: Promise<T>): Generator<Promise<T>, T, T> {
  return yield promise;
}
