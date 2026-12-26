/**
 * Set that stays empty. `Object.freeze` does not protect a set's entries, so the mutators are overridden.
 */
class EmptySet extends Set<never> {
  public override add(): never {
    throw new TypeError("EMPTY_SET is shared and cannot take entries.");
  }

  public override delete(): boolean {
    return false;
  }

  public override clear(): void {}
}

/**
 * Shared empty set, for a stable default that never changes identity.
 *
 * Fits a `ReadonlySet<T>` of any element type. Adding to it throws.
 */
export const EMPTY_SET: ReadonlySet<never> = Object.freeze(new EmptySet());
