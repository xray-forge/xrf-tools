import { DOMAttributes, KeyboardEvent, PointerEvent, useCallback, useEffect, useMemo, useRef } from "react";

/**
 * Button handlers that track a hold by pointer or keyboard.
 */
export type THoldHandlers = Required<
  Pick<DOMAttributes<HTMLButtonElement>, "onBlur" | "onKeyDown" | "onKeyUp" | "onLostPointerCapture" | "onPointerDown">
>;

/**
 * Keys that press a button.
 */
const HOLD_KEYS: ReadonlyArray<string> = [" ", "Enter"];

/**
 * Tracks whether a button is held, by the primary pointer button or the keyboard.
 *
 * @param onChange - Called once per change; a button unmounted while held is released.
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
      // A release, a cancel and a lost capture all end here.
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
