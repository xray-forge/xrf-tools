import { Logger } from "@xrf/logging";
import { Nullable, Optional } from "@xrf/types";

import { bumpLocalStorageRevision } from "@/core/storage/revision";

/**
 * Reads a raw local storage value.
 *
 * @param key - Storage key to read.
 * @returns The stored value, or `null` when unavailable or absent.
 */
export function getLocalStorageValue(key: string): Nullable<string> {
  return window.localStorage ? window.localStorage.getItem(key) : null;
}

/**
 * Stores a raw value, or removes the key when the value is `null`.
 *
 * Does nothing but log when storage is unavailable.
 *
 * @param key - Storage key to write.
 * @param value - Value to store, or `null` to clear the key.
 */
export function setLocalStorageValue(key: string, value: Nullable<string>): void {
  if (window.localStorage) {
    Logger.debug("Write local storage value:", key);
  } else {
    Logger.warn("Local storage is not available during write:", key);

    return;
  }

  if (value === null) {
    window.localStorage.removeItem(key);
  } else {
    window.localStorage.setItem(key, value);
  }

  bumpLocalStorageRevision();
}

/**
 * Lists every local storage key, including those of other writers.
 *
 * @returns The keys in storage order, or none when storage is unavailable.
 */
export function listLocalStorageKeys(): Array<string> {
  const storage: Optional<Storage> = window.localStorage;

  if (!storage) {
    return [];
  }

  const keys: Array<string> = [];

  for (let index = 0; index < storage.length; index += 1) {
    const key: Nullable<string> = storage.key(index);

    if (key !== null) {
      keys.push(key);
    }
  }

  return keys;
}

/**
 * Removes every local storage key, including those of other writers.
 */
export function clearLocalStorage(): void {
  if (!window.localStorage) {
    Logger.warn("Local storage is not available during clear");

    return;
  }

  Logger.debug("Clear local storage");
  window.localStorage.clear();
  bumpLocalStorageRevision();
}

/**
 * Parses a JSON value from local storage.
 *
 * @param key - Storage key to read.
 * @returns The parsed value, or `null` when storage is unavailable or the key is absent.
 *
 * @throws {SyntaxError} When the content is not JSON.
 */
export function parseLocalStorageValue(key: string): unknown {
  const raw: Nullable<string> = getLocalStorageValue(key);

  return raw === null ? null : JSON.parse(raw);
}

/**
 * Parses a JSON value from local storage, logging content that does not parse.
 *
 * @param key - Storage key to read.
 * @returns The parsed value, or `null` when storage is unavailable, the key is absent, or the content does not parse.
 */
export function parseLocalStorageValueSafe(key: string): unknown {
  try {
    return parseLocalStorageValue(key);
  } catch (error: unknown) {
    Logger.warn("Discarding unreadable local storage value:", key, error);

    return null;
  }
}

/**
 * Stores a raw value, logging a failure instead of throwing it.
 *
 * @param key - Storage key to write.
 * @param value - Value to store, or `null` to clear the key.
 */
export function setLocalStorageValueSafe(key: string, value: Nullable<string>): void {
  try {
    setLocalStorageValue(key, value);
  } catch (error: unknown) {
    // Typically an exceeded quota; the Settings storage section shows the size and clears it.
    Logger.warn("Failed to write local storage value:", key, error);
  }
}
