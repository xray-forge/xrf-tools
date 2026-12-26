import { Nullable } from "@xrf/types";

/**
 * Renderer contract type with every float as a plain number.
 *
 * The generated contract types an `f32` as `number | null`, since a NaN crosses as null. The tool never holds or sends
 * one.
 */
export type TSettled<T> = [T] extends [Nullable<number>]
  ? [T] extends [null]
    ? T
    : number
  : T extends ReadonlyArray<unknown>
    ? { readonly [K in keyof T]: TSettled<T[K]> }
    : T extends object
      ? { [K in keyof T]: TSettled<T[K]> }
      : T;
