import type { StoredState } from "./types";
const countdown = document.querySelector<HTMLElement>("#countdown")!;
const ends = document.querySelector<HTMLElement>("#ends")!;
let ending = 0;

void chrome.storage.local.get(["sessions"]).then((state: Partial<StoredState>) => {
  const active = (state.sessions ?? []).filter((session) => new Date(session.endsAt).getTime() > Date.now()).sort((a,b) => new Date(a.endsAt).getTime() - new Date(b.endsAt).getTime());
  ending = active[0] ? new Date(active[0].endsAt).getTime() : 0;
  update(); window.setInterval(update, 1000);
});
function update() {
  if (!ending) { countdown.textContent = "Active"; ends.textContent = "The desktop engine controls this session."; return; }
  const remaining = Math.max(0, ending - Date.now());
  if (!remaining) { countdown.textContent = "0:00"; ends.textContent = "Access has been restored. You may close this tab."; return; }
  const h = Math.floor(remaining / 3_600_000), m = Math.floor((remaining % 3_600_000) / 60_000), s = Math.floor((remaining % 60_000) / 1000);
  countdown.textContent = h ? `${h}h ${m}m` : `${m}:${String(s).padStart(2,"0")}`;
  ends.textContent = `Ends ${new Intl.DateTimeFormat(undefined,{timeStyle:"short"}).format(new Date(ending))}`;
}
