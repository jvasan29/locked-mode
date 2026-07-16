const tabsContainer = document.querySelector<HTMLDivElement>("#tabs")!;
const form = document.querySelector<HTMLFormElement>("#tabs-form")!;
const statusElement = document.querySelector<HTMLDivElement>("#status")!;

void loadTabs();
form.addEventListener("submit", async (event) => {
  event.preventDefault();
  const domains = [...document.querySelectorAll<HTMLInputElement>('input[name="domain"]:checked')].map((input) => input.value);
  if (!domains.length) { statusElement.textContent = "Choose at least one website."; return; }
  const stored = await chrome.storage.local.get(["selectedDomains"]);
  const selectedDomains = [...new Set([...(stored.selectedDomains ?? []), ...domains])];
  await chrome.storage.local.set({ selectedDomains });
  try { await chrome.runtime.sendNativeMessage("dev.lockedmode.native", { type: "selectDomains", domains }); statusElement.textContent = `${domains.length} domain${domains.length === 1 ? "" : "s"} sent to Locked Mode.`; }
  catch { statusElement.textContent = "Saved here. Open the desktop app to finish adding them."; }
});

async function loadTabs() {
  const tabs = await chrome.tabs.query({});
  const seen = new Set<string>();
  const sites = tabs.flatMap((tab) => {
    try {
      if (!tab.url?.startsWith("http")) return [];
      const hostname = new URL(tab.url).hostname.toLowerCase();
      if (seen.has(hostname)) return [];
      seen.add(hostname); return [{ hostname, title: tab.title || hostname, favicon: tab.favIconUrl }];
    } catch { return []; }
  }).slice(0, 30);
  if (!sites.length) { tabsContainer.innerHTML = '<p class="empty">No regular website tabs are open.</p>'; return; }
  for (const site of sites) {
    const label = document.createElement("label"); label.className = "tab-row";
    const input = document.createElement("input"); input.type = "checkbox"; input.name = "domain"; input.value = site.hostname;
    const favicon = document.createElement("span"); favicon.className = "favicon"; if (site.favicon) favicon.style.backgroundImage = `url(${CSS.escape(site.favicon)})`;
    const copy = document.createElement("span"); const strong = document.createElement("strong"); strong.textContent = site.title; const small = document.createElement("small"); small.textContent = site.hostname; copy.append(strong, small);
    label.append(input, favicon, copy); tabsContainer.append(label);
  }
}

export {};
