// The civilization protocol's cancels: what each request says of them.

import { NONE, type Cancels } from "../../wire/cancel.js";
import { CANCELS as agents_message } from "./agents/message/client/channel_request/frame.js";
import { CANCELS as agents_list } from "./agents/list/client/channel_request/frame.js";
import { CANCELS as agents_templates_list } from "./agents/templates/list/client/channel_request/frame.js";
import { CANCELS as tools_templates_list } from "./tools/templates/list/client/channel_request/frame.js";
import { CANCELS as providers_list } from "./providers/list/client/channel_request/frame.js";
import { CANCELS as accounts_list } from "./accounts/list/client/channel_request/frame.js";
import { CANCELS as roles_list } from "./roles/list/client/channel_request/frame.js";
import { CANCELS as agents_download } from "./agents/download/client/channel_request/frame.js";
import { CANCELS as agents_upload } from "./agents/upload/client/channel_request/frame.js";
import { CANCELS as agents_transfer } from "./agents/transfer/client/channel_request/frame.js";
import { CANCELS as agents_filetree } from "./agents/filetree/client/channel_request/frame.js";
import { CANCELS as postgres_list } from "./postgres/list/client/channel_request/frame.js";
import { CANCELS as civilizations_list } from "./civilizations/list/client/channel_request/frame.js";
import { CANCELS as tools_list } from "./tools/list/client/channel_request/frame.js";
import { CANCELS as tools_filetree } from "./tools/filetree/client/channel_request/frame.js";
import { CANCELS as tools_download } from "./tools/download/client/channel_request/frame.js";
import { CANCELS as tools_upload } from "./tools/upload/client/channel_request/frame.js";
import { CANCELS as tools_transfer } from "./tools/transfer/client/channel_request/frame.js";
import { CANCELS as events_list } from "./events/list/client/channel_request/frame.js";
import { CANCELS as logs } from "./logs/client/channel_request/frame.js";
import { CANCELS as agents_exec } from "./agents/exec/client/channel_request/frame.js";
import { CANCELS as tools_exec } from "./tools/exec/client/channel_request/frame.js";
import { CANCELS as agents_terminal } from "./agents/terminal/client/channel_request/frame.js";
import { CANCELS as tools_terminal } from "./tools/terminal/client/channel_request/frame.js";
import { CANCELS as tools_frontend } from "./tools/frontend/client/channel_request/frame.js";
import { CANCELS as agents_connect } from "./agents/connect/client/channel_request/frame.js";
import { CANCELS as identities_login } from "./identities/login/client/channel_request/frame.js";
import { CANCELS as images_read } from "./images/read/client/channel_request/frame.js";
import { CANCELS as images_list } from "./images/list/client/channel_request/frame.js";
import { CANCELS as images_push } from "./images/push/client/channel_request/frame.js";
import { CANCELS as images_publish } from "./images/publish/client/channel_request/frame.js";
import { CANCELS as requests_list } from "./requests/list/client/channel_request/frame.js";
import { CANCELS as requests_create } from "./requests/create/client/channel_request/frame.js";
import { CANCELS as images_merge } from "./images/merge/client/channel_request/frame.js";
import { CANCELS as postgres_compartments_list } from "./postgres/compartments/list/client/channel_request/frame.js";
import { CANCELS as postgres_compartments_connect } from "./postgres/compartments/connect/client/channel_request/frame.js";
import { CANCELS as tools_api } from "./tools/api/client/channel_request/frame.js";

/**
 * What the request whose payload is `payload` says of cancels (see
 * `wire/cancel.ts`), read off its first byte, the request's tag: the
 * endpoint's own `CANCELS`, or `NONE` for a request answered once.
 * The table `wire.client.dial` is given for a civilization, as the Rust's
 * `civilization::endpoints::cancels` is.
 */
export function cancels(payload: Uint8Array): Cancels {
  switch (payload[0]) {
    case 3:
      return agents_message;
    case 4:
      return requests_list;
    case 5:
      return agents_list;
    case 11:
      return agents_templates_list;
    case 27:
      return tools_templates_list;
    case 33:
      return providers_list;
    case 47:
      return accounts_list;
    case 54:
      return roles_list;
    case 59:
      return agents_download;
    case 60:
      return agents_upload;
    case 61:
      return agents_transfer;
    case 76:
      return agents_filetree;
    case 80:
      return postgres_list;
    case 84:
      return civilizations_list;
    case 89:
      return tools_list;
    case 94:
      return tools_filetree;
    case 95:
      return tools_download;
    case 96:
      return tools_upload;
    case 97:
      return tools_transfer;
    case 109:
      return events_list;
    case 114:
      return logs;
    case 115:
      return agents_exec;
    case 117:
      return tools_exec;
    case 118:
      return agents_terminal;
    case 120:
      return tools_terminal;
    case 122:
      return tools_frontend;
    case 124:
      return agents_connect;
    case 128:
      return identities_login;
    case 145:
      return images_read;
    case 159:
      return images_list;
    case 160:
      return images_push;
    case 164:
      return images_publish;
    case 166:
      return requests_create;
    case 167:
      return images_merge;
    case 168:
      return postgres_compartments_list;
    case 176:
      return postgres_compartments_connect;
    case 174:
      return tools_api;
    default:
      return NONE;
  }
}
