import { jest } from "@jest/globals";

/**
 * Part of Tauri's close event that the page uses.
 */
export interface IMockCloseRequestedEvent {
  preventDefault: () => void;
}

type TMockCloseListener = (event: IMockCloseRequestedEvent) => void | Promise<void>;

const windowState: { isMaximized: boolean; listeners: Array<() => void>; closeListeners: Array<TMockCloseListener> } = {
  isMaximized: false,
  listeners: [],
  closeListeners: [],
};

/**
 * Mocked Tauri window for component tests.
 */
export const mockAppWindow = {
  label: "main",
  isMaximized: jest.fn(async (): Promise<boolean> => windowState.isMaximized),
  minimize: jest.fn(async (): Promise<void> => undefined),
  close: jest.fn(async (): Promise<void> => undefined),
  toggleMaximize: jest.fn(async (): Promise<void> => setMockWindowMaximized(!windowState.isMaximized)),
  onCloseRequested: jest.fn(async (handler: TMockCloseListener): Promise<() => void> => {
    windowState.closeListeners.push(handler);

    return () => {
      windowState.closeListeners = windowState.closeListeners.filter((it: TMockCloseListener) => it !== handler);
    };
  }),
  onResized: jest.fn(async (handler: () => void): Promise<() => void> => {
    windowState.listeners.push(handler);

    return () => {
      windowState.listeners = windowState.listeners.filter((it: () => void) => it !== handler);
    };
  }),
};

/**
 * Sets whether the mocked window is maximized and notifies the resize listeners.
 */
export function setMockWindowMaximized(next: boolean): void {
  windowState.isMaximized = next;

  for (const listener of windowState.listeners) {
    listener();
  }
}

/**
 * Requests a close of the mocked window through the page's listeners, as the caption button or `Alt+F4` does.
 *
 * @returns Whether a listener prevented the close.
 */
export async function requestMockWindowClose(): Promise<boolean> {
  let isPrevented: boolean = false;

  for (const listener of [...windowState.closeListeners]) {
    await listener({ preventDefault: () => (isPrevented = true) });
  }

  return isPrevented;
}

/**
 * Restores the mocked window to its initial state.
 */
export function resetMockAppWindow(): void {
  windowState.isMaximized = false;
  windowState.listeners = [];
  windowState.closeListeners = [];
}
