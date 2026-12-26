import { noop } from "@/lib/callbacks/noop";

/**
 * Promise that a test settles by hand.
 */
export interface IDeferred<T> {
  readonly promise: Promise<T>;
  readonly resolve: (value: T) => void;
  readonly reject: (error: Error) => void;
}

/**
 * Creates a promise with the functions that settle it.
 */
export function deferred<T>(): IDeferred<T> {
  let resolve: (value: T) => void = noop;
  let reject: (error: Error) => void = noop;

  const promise: Promise<T> = new Promise<T>((settle, fail) => {
    resolve = settle;
    reject = fail;
  });

  return { promise, reject, resolve };
}

/**
 * Runs the queued microtasks, so code awaiting a settled promise continues.
 *
 * Ten turns cover the chains of the services' flows. Use Jest's fake timers to advance a timer.
 */
export async function flush(): Promise<void> {
  for (let index: number = 0; index < 10; index += 1) {
    await Promise.resolve();
  }
}
