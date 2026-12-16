export const name = "ClearURLs";
export const permissions = ["messages", "hooks"];
const TRACKERS = new Set(["utm_source","utm_medium","utm_campaign","utm_term","utm_content","fbclid","gclid","si","igshid","mc_cid","mc_eid"]);
function cleanUrl(raw) {
  try {
    const u = new URL(raw);
    for (const k of [...u.searchParams.keys()]) {
      if (TRACKERS.has(k.toLowerCase())) u.searchParams.delete(k);
    }
    return u.toString();
  } catch { return raw; }
}
export function start() {
  return onecord.hook('messages:beforeSend', (d) => {
    if (d && typeof d.content === 'string') {
      d.content = d.content.replace(/https?:\/\/[^\s<>]+/g, cleanUrl);
    }
    return d;
  });
}
