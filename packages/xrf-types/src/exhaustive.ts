/**
 * Checks that a switch handles every case: a missing one fails to compile, and an undeclared value throws.
 *
 * @param value - Remainder of the switch, `never` once every case is handled.
 */
export function assertExhaustive(value: never): never {
  throw new TypeError(`Unhandled case: ${JSON.stringify(value)}`);
}
