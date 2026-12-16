// @name FakeNitro
// @permissions messages, ui, hooks
export function start() { return onecord.hook('messages:beforeSend', (d) => d); }
