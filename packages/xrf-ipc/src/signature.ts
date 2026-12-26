/**
 * Parameters of the generated wrapper `F`, in order.
 */
type IpcParameters<F> = F extends (...parameters: infer P) => unknown ? P : never;

/**
 * Arguments of the generated wrapper `F` as a record, keyed by the parameter names `N` in order.
 *
 * It is derived from the wrapper, so its types match the wrapper's, including retyped enums.
 */
export type IpcArguments<F, N extends ReadonlyArray<string>> = {
  [K in keyof N as K extends `${number}` ? N[K] : never]: IpcParameters<F>[K & keyof IpcParameters<F>];
};

/**
 * Arguments and result of one generated command.
 */
export interface IIpcCommandSignature<F, N extends ReadonlyArray<string>> {
  args: IpcArguments<F, N>;
  result: F extends (...parameters: never) => Promise<infer R> ? R : never;
}

/**
 * Arguments of one generated bulk route, which returns bytes.
 */
export interface IIpcBulkRouteSignature<F, N extends ReadonlyArray<string>> {
  args: IpcArguments<F, N>;
}
