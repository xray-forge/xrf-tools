import "@testing-library/jest-dom";

import { afterEach } from "@jest/globals";
import { cleanup } from "@testing-library/react";
import { LOGGER_CONFIG } from "@xrf/logging";

// Tests do not assert what a hook or boundary logs about a failure.
LOGGER_CONFIG.setEnabled(false);

afterEach(() => {
  cleanup();
});
