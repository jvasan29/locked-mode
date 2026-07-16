import type { Session, StoredState } from "./types";

const HOST = "dev.lockedmode.native";
const RULE_START = 10_000;

chrome.runtime.onInstalled.addListener(() => { chrome.alarms.create("sync-rules", { periodInMinutes: 1 }); void syncFromNative(); });
chrome.runtime.onStartup.addListener(() => void syncFromNative());
chrome.alarms.onAlarm.addListener((alarm) => { if (alarm.name === "sync-rules") void syncFromNative(); });
chrome.storage.onChanged.addListener((changes) => { if (changes.sessions) void applyRules((changes.sessions.newValue ?? []) as Session[]); });

async function syncFromNative() {
  try {
    const response = await chrome.runtime.sendNativeMessage(HOST, { type: "getActiveRules" }) as { type: string; sessions?: Session[] };
    if (response.type === "activeRules" && response.sessions) {
      await chrome.storage.local.set({ sessions: response.sessions, lastSync: new Date().toISOString() } satisfies Partial<StoredState>);
      await applyRules(response.sessions);
    }
  } catch {
    const stored = await chrome.storage.local.get(["sessions"]) as Partial<StoredState>;
    await applyRules(stored.sessions ?? []);
  }
}

async function applyRules(sessions: Session[]) {
  const now = Date.now();
  const active = sessions.filter((session) => new Date(session.endsAt).getTime() > now);
  const domains = [...new Set(active.flatMap((session) => session.targets.sites.map((site) => site.hostname.toLowerCase())))]
  const existing = await chrome.declarativeNetRequest.getDynamicRules();
  const rules: chrome.declarativeNetRequest.Rule[] = domains.map((hostname, index) => ({
    id: RULE_START + index,
    priority: 100,
    action: { type: chrome.declarativeNetRequest.RuleActionType.REDIRECT, redirect: { extensionPath: "/blocked.html" } },
    condition: { urlFilter: `||${hostname}^`, resourceTypes: [chrome.declarativeNetRequest.ResourceType.MAIN_FRAME] },
  }));
  await chrome.declarativeNetRequest.updateDynamicRules({ removeRuleIds: existing.filter((rule) => rule.id >= RULE_START).map((rule) => rule.id), addRules: rules });
  if (!domains.length) return;
  const tabs = await chrome.tabs.query({});
  await Promise.all(tabs.map(async (tab) => {
    if (!tab.id || !tab.url || tab.url.startsWith(chrome.runtime.getURL(""))) return;
    try { const host = new URL(tab.url).hostname.toLowerCase(); if (domains.some((domain) => host === domain || host.endsWith(`.${domain}`))) await chrome.tabs.update(tab.id, { url: chrome.runtime.getURL("blocked.html") }); } catch { /* restricted browser page */ }
  }));
}
