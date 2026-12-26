/**
 * Format of the application's local storage keys: `xrf.<namespace>.<name>`.
 *
 * A dot separates levels, and a level of several words is in kebab case, as a tool id is (`configs-verifier`).
 */

/**
 * First level of every key.
 */
const ROOT: string = "xrf";

export enum EStorageNamespace {
  /** Current value of a form field. */
  FORM = "form",
  /** Recent values of a form field. */
  FORM_RECENTS = "form-recents",
  /** Open side panels and their widths. */
  PANELS = "panels",
  /** Application-wide settings, one value each. */
  PREFERENCE = "preference",
}

/**
 * Builds a storage key.
 *
 * Not exported from this directory's index, so only `keys.ts` creates keys.
 *
 * @param namespace - Namespace the key belongs to.
 * @param segments - Levels below the namespace, outermost first.
 * @returns The storage key.
 */
export function buildStorageKey(namespace: EStorageNamespace, ...segments: ReadonlyArray<string>): string {
  return [ROOT, namespace, ...segments].join(".");
}

/**
 * Returns whether a key is nested under a namespace.
 *
 * The test includes the trailing dot, so `form` does not match `form-recents`.
 *
 * @param key - Storage key to classify.
 * @param namespace - Namespace to test against.
 */
export function isInStorageNamespace(key: string, namespace: EStorageNamespace): boolean {
  return key.startsWith(`${ROOT}.${namespace}.`);
}
