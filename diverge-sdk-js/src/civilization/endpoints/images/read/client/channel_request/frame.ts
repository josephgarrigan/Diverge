// The channels a caller opens on the civilization's read scope: the
// provider read scope's own, the same tags and the same bodies — `0` a
// manifest, `1` a blob, `2` the proof, `3` the cancel, `4` the
// document, `5` to `7` its three icons, `8` enough, `9` a blob's
// cancel — and what it says of cancels, re-exported
// here since the path says this scope's channel requests live here,
// and they do.

import type * as source from "../../../../../../provider/endpoints/images/read/client/channel_request/frame.js";
export type Frame = source.Frame;
export { encode, CANCELS } from "../../../../../../provider/endpoints/images/read/client/channel_request/frame.js";
