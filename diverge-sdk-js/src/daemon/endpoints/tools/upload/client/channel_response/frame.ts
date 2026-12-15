// A piece of the file, or a failure: the provider protocol's volume
// write content answer, since the exchange is the same. Re-exported
// rather than copied: the path says this scope's answer lives here,
// and it does.

import type * as source from "../../../../../../provider/endpoints/volumes/write/client/channel_response/frame.js";
export type Frame = source.Frame;
export { encode, decode } from "../../../../../../provider/endpoints/volumes/write/client/channel_response/frame.js";
