import type { NetworkEnableParams } from "@capubridge/cdp-protocol";

const MB = 1024 * 1024;

/** Largest request or response body the app's WebView keeps for later reads. */
export const MAX_KEPT_BODY_BYTES = 20 * MB;

/** All bodies the app's WebView keeps at once; the oldest are dropped past it. */
export const MAX_KEPT_BODIES_BYTES = 100 * MB;

/**
 * Buffers for every `Network.enable` sent on a target's DevTools session. The last enable on a
 * session wins, so the network panel and the session recorder must send the same values, or
 * starting a recording silently shrinks what the panel can still read. Bodies count against
 * both limits; a body over `MAX_KEPT_BODY_BYTES` is never kept, so it can never be read back.
 * Android's own defaults (5 MB per body, 10 MB in all) are too small for uploads.
 */
export const NETWORK_CAPTURE_BUFFERS: NetworkEnableParams = {
  maxTotalBufferSize: MAX_KEPT_BODIES_BYTES,
  maxResourceBufferSize: MAX_KEPT_BODY_BYTES,
  maxPostDataSize: 64 * 1024,
};
