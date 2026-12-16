export const name = "NoTrack";
export const permissions = ["http", "hooks"];
export function start() {
  return onecord.hook('http:beforeSend', (r) =>
    /\/api\/v\d+\/(science|metrics|track)|error-reporting-proxy|sentry\.io|sentry-cdn\.com/i.test(r?.url || '')
      ? { cancel: true }
      : undefined
  );
}
