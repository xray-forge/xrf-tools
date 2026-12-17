import { DOMAttributes, KeyboardEvent, PointerEvent, useCallback, useEffect, useMemo, useRef } from "react";

/** What a button takes to be held down by a pointer or the keyboard. */
export type THoldHandlers = Required<
  Pick<DOMAttributes<HTMLButtonElement>, "onBlur" | "onKeyDown" | "onKeyUp" | "onLostPointerCapture" | "onPointerDown">
>;

/** Keys a button is pressed by. */
const HOLD_KEYS: ReadonlyArray<string> = [" ", "Enter"];

/**
 * @param onChange - Told whether the button is held, once for each change; it is let go where it unmounts held.
 * @returns The handlers to give the button.
 */
export function useHold(onChange: (isHeld: boolean) => void): THoldHandlers {
  const isHeldRef = useRef<boolean>(false);
  const onChangeRef = useRef<(isHeld: boolean) => void>(onChange);

  const onSet = useCallback((isHeld: boolean): void => {
    if (isHeldRef.current !== isHeld) {
      isHeldRef.current = isHeld;
      onChangeRef.current(isHeld);
    }
  }, []);

  useEffect(() => {
    onChangeRef.current = onChange;
  }, [onChange]);

  useEffect(() => () => onSet(false), [onSet]);

  return useMemo(
    () => ({
      onBlur: () => onSet(false),
      onKeyDown: (event: KeyboardEvent<HTMLButtonElement>) => {
        if (HOLD_KEYS.includes(event.key)) {
          onSet(true);
        }
      },
      onKeyUp: (event: KeyboardEvent<HTMLButtonElement>) => {
        if (HOLD_KEYS.includes(event.key)) {
          onSet(false);
        }
      },
      // Letting go, a cancel and a lost capture all end in this one.
      onLostPointerCapture: () => onSet(false),
      onPointerDown: (event: PointerEvent<HTMLButtonElement>) => {
        if (event.button === 0) {
          event.currentTarget.setPointerCapture(event.pointerId);
          onSet(true);
        }
      },
    }),
    [onSet]
  );
}
