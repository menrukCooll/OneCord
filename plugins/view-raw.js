export const name = "ViewRaw";
export const permissions = ["commands", "messages", "ui"];
export function start() {
  onecord.commands.register('viewraw', 'ViewRaw', () => onecord.ui.toast('ViewRaw'));
}
