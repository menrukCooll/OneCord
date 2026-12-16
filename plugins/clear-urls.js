// @name ClearURLs
// @permissions messages, hooks
export function start() { return onecord.hook('messages:beforeSend', (d) => d); }
