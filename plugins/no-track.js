// @name NoTrack
// @permissions http, hooks
export function start() { return onecord.hook('http:beforeSend', (r) => /\/api\/v\d+\/(science|metrics)|sentry\.io/i.test(r?.url || '') ? { cancel: true } : undefined); }
