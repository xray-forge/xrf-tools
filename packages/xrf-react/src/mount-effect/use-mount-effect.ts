import { EffectCallback, useEffect, useRef } from "react";

/**
 * Runs an effect once, when the component mounts.
 *
 * The effect sees the values of the first render only, so use it for one-off work such as prefilling a form.
 *
 * @param effect - Effect to run on mount, optionally returning a cleanup to run on unmount.
 */
export function useMountEffect(effect: EffectCallback): void {
  const effectRef = useRef<EffectCallback>(effect);

  useEffect(() => effectRef.current(), []);
}
