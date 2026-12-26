/**
 * Promise of a flow, which can be cancelled.
 */
export type TCancellablePromise<T> = Promise<T> & { cancel: () => void };

/**
 * Return type of a flow decorated method.
 *
 * The sent-in type stays `any`, because a narrower one rejects delegation with `yield* call(...)`.
 */
export type TFlow<R = void> = Generator<any, R, any>;
