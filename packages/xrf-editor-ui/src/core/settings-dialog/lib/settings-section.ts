/**
 * Sections of the settings dialog.
 */
export enum ESettingsSection {
  GENERAL = "general",
  RENDER = "render",
  AUDIO = "audio",
  STORAGE = "storage",
  IPC = "ipc",
  JOBS = "jobs",
  ABOUT = "about",
}

export const SETTINGS_SECTION_LABELS: Readonly<Record<ESettingsSection, string>> = {
  [ESettingsSection.GENERAL]: "General",
  [ESettingsSection.RENDER]: "Rendering",
  [ESettingsSection.AUDIO]: "Audio",
  [ESettingsSection.STORAGE]: "Storage",
  [ESettingsSection.IPC]: "IPC",
  [ESettingsSection.JOBS]: "Jobs",
  [ESettingsSection.ABOUT]: "About",
};

/**
 * Sections in display order.
 */
export const SETTINGS_SECTIONS: ReadonlyArray<ESettingsSection> = [
  ESettingsSection.GENERAL,
  ESettingsSection.RENDER,
  ESettingsSection.AUDIO,
  ESettingsSection.STORAGE,
  ESettingsSection.IPC,
  ESettingsSection.JOBS,
  ESettingsSection.ABOUT,
];
