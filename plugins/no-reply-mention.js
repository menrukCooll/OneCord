export const name = "NoReplyMention";
export const permissions = ["messages", "hooks"];
export function start() {
  return onecord.hook('messages:beforeSend', (d) => {
    if (d?.message_reference) {
      d.allowed_mentions = { ...(d.allowed_mentions || {}), replied_user: false };
    }
    return d;
  });
}
