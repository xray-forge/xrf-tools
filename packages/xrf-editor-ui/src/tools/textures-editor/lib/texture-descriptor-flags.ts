/**
 * Returns whether a bit of the flag word is set.
 *
 * @param flags - Flag word as the descriptor stores it.
 * @param bit - Mask of the bit, from the backend's vocabulary.
 */
export function hasTextureFlag(flags: number, bit: number): boolean {
  return (flags & bit) !== 0;
}

/**
 * Sets or clears one bit of the flag word. Every other bit is kept, including those the SDK does not name.
 *
 * @param flags - Flag word as the descriptor stores it.
 * @param bit - Mask of the bit to change.
 * @param isSet - Whether to set the bit.
 * @returns The new word, unsigned as the backend reads it.
 */
export function withTextureFlag(flags: number, bit: number, isSet: boolean): number {
  return (isSet ? flags | bit : flags & ~bit) >>> 0;
}
