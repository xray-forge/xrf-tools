/**
 * Calls a function at once and returns its result, so an expression with several branches can stay local.
 */
export function inline<T = void>(callback: () => T): T {
  return callback();
}
