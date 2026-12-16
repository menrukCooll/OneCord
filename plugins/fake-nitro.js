export const name = "FakeNitro";
export const permissions = ["messages", "ui", "hooks"];
export function start() {
  return onecord.hook('messages:beforeSend', (d) => {
    if (!d || typeof d.content !== 'string') return d;
    if (Array.isArray(d.fakeNitroEmojis) && d.fakeNitroEmojis.length > 0) {
      const links = d.fakeNitroEmojis
        .filter((e) => e && /^\d+$/.test(String(e.id)))
        .map((e) => `https://cdn.discordapp.com/emojis/${e.id}.${e.animated ? 'gif' : 'webp'}?size=48`);
      if (links.length) d.content = `${d.content} ${links.join(' ')}`.trim();
      delete d.fakeNitroEmojis;
    }
    return d;
  });
}
