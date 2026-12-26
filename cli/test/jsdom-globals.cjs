// Fills gaps in jsdom before any module is imported, for every member whose tests render React.
//
// Dependencies read these browser and Node globals at import time, before a `setupFilesAfterEnv` hook could run. A
// member registers its own mocks from that hook.
const { TextDecoder, TextEncoder } = require("node:util");

if (typeof global.TextEncoder === "undefined") {
  global.TextEncoder = TextEncoder;
}

if (typeof global.TextDecoder === "undefined") {
  global.TextDecoder = TextDecoder;
}

if (typeof global.structuredClone === "undefined") {
  global.structuredClone = (value) => JSON.parse(JSON.stringify(value));
}

// Element measuring in `@xrf/react` uses it.
if (typeof global.ResizeObserver === "undefined") {
  global.ResizeObserver = class {
    observe() {}
    unobserve() {}
    disconnect() {}
  };
}

// jsdom implements neither. Each URL is unique, so a test can check that the one created was also revoked.
if (typeof URL.createObjectURL === "undefined") {
  let nextObjectUrlId = 0;

  URL.createObjectURL = () => `blob:mock/${(nextObjectUrlId += 1)}`;
  URL.revokeObjectURL = () => {};
}

// MUI's color scheme support queries this during render.
if (typeof window !== "undefined" && !window.matchMedia) {
  window.matchMedia = (query) => ({
    matches: false,
    media: query,
    onchange: null,
    addEventListener: () => {},
    removeEventListener: () => {},
    addListener: () => {},
    removeListener: () => {},
    dispatchEvent: () => false,
  });
}

// jsdom has no drawing context and logs a "Not implemented" error with a full React stack on every `getContext` call.
// This is an assignment rather than a spy, since a test's `restoreAllMocks` would undo a spy.
if (typeof HTMLCanvasElement !== "undefined") {
  HTMLCanvasElement.prototype.getContext = () => null;
}
