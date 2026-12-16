export const name = "MessageLogger";
export const permissions = ["gateway", "messages", "ui"];
export function start() {
  return onecord.gateway.on('MESSAGE_DELETE', (e) => {
    onecord.messages.markDeleted(String(e.payload.channel_id), String(e.payload.id));
    return false;
  });
}
