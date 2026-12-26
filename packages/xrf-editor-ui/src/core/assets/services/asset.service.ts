import { Injectable, OnDeactivation } from "@wirestate/core";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { urlToImage } from "@/core/assets/lib/url-to-image";

/**
 * Service that owns the object URLs an editor creates.
 */
@Injectable()
export class AssetService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** URLs held by a caller's key, so a new one replaces the old. */
  private readonly keyed: Map<string, string> = new Map();

  /** URLs that the caller must release. */
  private readonly loose: Set<string> = new Set();

  /**
   * Releases every URL still held.
   */
  @OnDeactivation()
  public onDeactivation(): void {
    if (this.heldCount) {
      this.log.info("Releasing held object URLs:", this.heldCount);
    }

    this.releaseAll();
  }

  /**
   * Creates a URL the caller must release. Prefer `swap` when there is a natural key, such as a selection.
   *
   * @param blob - Data for the object URL.
   * @returns The object URL.
   */
  public create(blob: Blob): string {
    const url: string = URL.createObjectURL(blob);

    this.log.info("Create object URLs:", url);

    this.loose.add(url);

    return url;
  }

  /**
   * Decodes a picture through a new object URL, which is released when decoding fails.
   *
   * @param blob - Encoded picture.
   * @returns The decoded picture; the caller must release its `src`.
   */
  public async createImage(blob: Blob): Promise<HTMLImageElement> {
    const url: string = this.create(blob);

    try {
      return await urlToImage(url);
    } catch (error) {
      this.release(url);
      throw error;
    }
  }

  /**
   * Replaces the URL held under a key.
   *
   * The new URL is created before the old one is revoked, so nothing renders a revoked URL, even when creating fails.
   *
   * @param key - Key whose URL is replaced.
   * @param blob - Data for the new URL.
   * @returns The new URL.
   */
  public swap(key: string, blob: Blob): string {
    const previous: Nullable<string> = this.keyed.get(key) ?? null;
    const url: string = URL.createObjectURL(blob);

    this.log.info("Swap object URLs:", url, "previous:", previous);

    this.keyed.set(key, url);

    if (previous) {
      URL.revokeObjectURL(previous);
    }

    return url;
  }

  /**
   * Releases a URL obtained from `create`; any other URL is ignored.
   *
   * @param url - Object URL to release.
   */
  public release(url: Nullable<string>): void {
    if (url && this.loose.delete(url)) {
      this.log.info("Revoke object URL:", url);

      URL.revokeObjectURL(url);
    }
  }

  /**
   * Releases the URL held under a key.
   *
   * @param key - Key whose URL is released.
   */
  public releaseKey(key: string): void {
    const url: Nullable<string> = this.keyed.get(key) ?? null;

    if (url) {
      this.log.info("Revoke object URL of key:", key, url);

      this.keyed.delete(key);
      URL.revokeObjectURL(url);
    }
  }

  /**
   * Number of URLs held, both keyed and owned by callers.
   */
  public get heldCount(): number {
    return this.keyed.size + this.loose.size;
  }

  public releaseAll(): void {
    for (const url of this.keyed.values()) {
      this.log.info("Revoke object URL:", url);
      URL.revokeObjectURL(url);
    }

    for (const url of this.loose) {
      this.log.info("Revoke object URL:", url);
      URL.revokeObjectURL(url);
    }

    this.keyed.clear();
    this.loose.clear();
  }
}
