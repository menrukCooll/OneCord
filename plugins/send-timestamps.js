export const name = "SendTimestamps";
export const permissions = ["commands", "messages"];
export function start() {
  onecord.commands.register('timestamp', 'Timestamp', () => `<t:${Math.floor(Date.now() / 1000)}:R>`);
}
