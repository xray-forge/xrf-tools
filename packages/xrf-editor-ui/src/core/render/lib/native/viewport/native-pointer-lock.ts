/**
 * Locks the pointer to an element, hiding it and reporting only its motion.
 *
 * Raw motion is the mouse's own counts without the system's acceleration, as the game reads it. A browser that refuses
 * it falls back to the system's adjusted motion.
 *
 * The browser requires a recent press, so the lock can be refused; the caller then drags unlocked.
 *
 * @param element - Element to lock the pointer to.
 * @param isRaw - Whether to request raw motion first.
 * @returns Whether the pointer is locked.
 */
export async function requestNativePointerLock(element: HTMLElement, isRaw: boolean): Promise<boolean> {
  if (isRaw) {
    try {
      await element.requestPointerLock({ unadjustedMovement: true });

      return true;
    } catch {
      // Raw motion refused; the adjusted lock below may still be granted.
    }
  }

  try {
    await element.requestPointerLock();

    return true;
  } catch {
    return false;
  }
}
