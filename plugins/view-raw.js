// @name ViewRaw
// @permissions messages, ui
export function start() { onecord.commands.register('viewraw', 'Показать JSON сообщения', () => onecord.ui.toast('ViewRaw активен')); }
