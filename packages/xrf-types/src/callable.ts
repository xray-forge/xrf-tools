/**
 * Function that takes the arguments `T` and returns `R`.
 */
export type Callable<T extends Array<unknown> = Array<unknown>, R = void> = (...args: T) => R;
