import { MouseEvent, SyntheticEvent } from "react";

export function stopPropagation(event: SyntheticEvent<HTMLElement>): void {
  event.stopPropagation();
}

/**
 * Wraps an action so its click does not reach the elements around it.
 *
 * Use it for a control inside something clickable, such as a button inside a clickable row.
 *
 * @param action - Action of the control.
 * @returns Handler that stops the event and then runs the action.
 */
export function withStoppedPropagation(action: () => void): (event: MouseEvent<HTMLElement>) => void {
  return (event: MouseEvent<HTMLElement>) => {
    event.stopPropagation();
    action();
  };
}
