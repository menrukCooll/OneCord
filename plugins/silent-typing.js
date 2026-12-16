export const name = "SilentTyping";
export const permissions = ["http", "hooks"];
export function start() {
  return onecord.hook('http:beforeSend', (r) =>
    /\/channels\/\d+\/typing(\?|$)/.test(r?.url || '') ? { cancel: true } : undefined
  );
}
