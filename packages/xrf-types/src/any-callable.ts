/**
 * Function that takes any arguments and returns `T`.
 */
export type AnyCallable<T = void> = (...args: Array<unknown>) => T;
