export {};

declare global {
  interface Window {
    /**
     * Build kind the binary recorded, set by its initialization script before any page script runs.
     */
    readonly __XRF_BUILD_KIND__?: string;
  }
}
