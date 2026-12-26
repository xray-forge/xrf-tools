import { XrfApplicationError } from "@xrf/errors";
import { Optional } from "@xrf/types";

/**
 * Returns the member of a generated enum that has the given value.
 *
 * @param enumeration - Generated enum object, such as `ETextureCatalogMode`.
 * @param value - Value received over IPC.
 * @returns The matching member.
 * @throws {XrfApplicationError} When no member has the value.
 */
export function toEnumMember<T extends string>(enumeration: Record<string, T>, value: `${T}`): T {
  const member: Optional<T> = Object.values(enumeration).find((candidate) => candidate === value);

  if (member === undefined) {
    throw new XrfApplicationError(`Unknown enumeration member "${value}", which no generated declaration holds.`);
  }

  return member;
}
