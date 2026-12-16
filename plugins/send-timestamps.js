// @name SendTimestamps
// @permissions messages
export function start() { onecord.commands.register('timestamp', 'Вставить метку времени', () => `<t:${Math.floor(Date.now()/1000)}:R>`); }
