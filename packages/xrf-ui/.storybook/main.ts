import * as path from "node:path";

import type { StorybookConfig } from "@storybook/react-vite";
import { default as tailwindcss } from "@tailwindcss/vite";
import { default as react } from "@vitejs/plugin-react";
import { mergeConfig, runnerImport } from "vite";

import type * as PreviewHead from "./preview-head";

/**
 * Preview head module, loaded through Vite's runner because it imports the kit's TypeScript.
 */
const PREVIEW_HEAD_ENTRY: string = path.resolve(import.meta.dirname, "preview-head.ts");

let previewHead: Promise<string> | null = null;

async function loadPreviewHead(): Promise<string> {
  const { module } = await runnerImport<typeof PreviewHead>(PREVIEW_HEAD_ENTRY);

  return module.getPreviewHeadHtml();
}

const config: StorybookConfig = {
  framework: "@storybook/react-vite",
  stories: ["../src/**/*.stories.tsx"],
  addons: ["@storybook/addon-a11y"],
  core: {
    disableTelemetry: true,
    // Also silences the release-notes notification, which nothing else in the menus does.
    disableWhatsNewNotifications: true,
  },
  features: {
    // Hides the sidebar's "Get started" checklist and its guide page in the settings menu.
    sidebarOnboardingChecklist: false,
    menuOnboardingChecklist: false,
  },
  previewHead: async (head: string) => {
    previewHead ??= loadPreviewHead().catch((error: unknown) => {
      previewHead = null;
      throw error;
    });

    return `${head}\n${await previewHead}`;
  },
  viteFinal: (base) => mergeConfig(base, { plugins: [tailwindcss(), react()] }),
};

export default config;
