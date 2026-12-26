import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { useEffect, useMemo, useState } from "react";

import { AssetService } from "@/core/assets/services";

/**
 * Creates an object URL for a preview, revoked when the picture is replaced, removed or unmounted.
 *
 * Unmounting has to release it, because leaving an editor does not deactivate its tool, and a URL that is never revoked
 * keeps its bytes for the life of the window. A view's byte offset is respected.
 *
 * @param key - Slot that holds the URL. Use one per picture on screen, or each would revoke the other's URL.
 * @param bytes - Encoded bytes, as a buffer or a view of one, or null when there is no picture.
 * @param type - MIME type of the bytes.
 * @returns The URL for an `img`, or null while there is no picture.
 */
export function useAssetUrl(key: string, bytes: Nullable<BlobPart>, type: string = "image/png"): Nullable<string> {
  const assetService: AssetService = useInjection(AssetService);

  const [url, setUrl] = useState<Nullable<string>>(null);

  const blob: Nullable<Blob> = useMemo(() => (bytes ? new Blob([bytes], { type }) : null), [bytes, type]);

  useEffect(() => {
    if (blob) {
      setUrl(assetService.swap(key, blob));
    } else {
      assetService.releaseKey(key);
      setUrl(null);
    }
  }, [assetService, blob, key]);

  // Released only on unmount: a swap keeps the old URL alive until its replacement exists.
  useEffect(() => () => assetService.releaseKey(key), [assetService, key]);

  return url;
}
