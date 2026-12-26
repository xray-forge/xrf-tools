import "@testing-library/jest-dom";

import { afterEach, jest } from "@jest/globals";
import { cleanup } from "@testing-library/react";
import { LOGGER_CONFIG } from "@xrf/logging";

// jsdom has no layout or native scrolling.
Object.defineProperty(HTMLElement.prototype, "scrollIntoView", { configurable: true, value: jest.fn() });

// Silences the failures that components log and handle.
LOGGER_CONFIG.setEnabled(false);

afterEach(async () => {
  cleanup();

  await new Promise((resolve) => setTimeout(resolve, 0));
});
