import { mockFetch } from "@xrf/ipc/testing";

/**
 * Replaces the page's `fetch` with the mocked loopback transport.
 */
export function mockTransport(): void {
  Object.defineProperty(globalThis, "fetch", { configurable: true, value: mockFetch, writable: true });
}
