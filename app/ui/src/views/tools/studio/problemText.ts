// A check's words in the app's language (1.2): the message by its key (i18n serverText), with
// the node titles, pin and setting labels and type names inside it as the language has them
// (nodeLang.ts localizeArgs).
import { serverText } from "../../../i18n";
import { localizeArgs } from "./nodeLang";

export const problemText = (p: { message: string; message_key?: string; message_args?: unknown }): string =>
  serverText({ ...p, message_args: localizeArgs(p.message_args) }, "message");
