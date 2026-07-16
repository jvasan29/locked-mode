import { AppWindow, Check, Globe2, Plus, Search, Trash2, X } from "lucide-react";
import { useMemo, useState } from "react";
import type { AppTarget, BlockProfile, SiteTarget } from "../types";
import { normalizeHostname } from "../lib/domain";

export function BlockLists({ profiles, apps, browserDomains, onSave, initialCreate = false }: { profiles: BlockProfile[]; apps: AppTarget[]; browserDomains: string[]; onSave: (profile: BlockProfile) => Promise<void>; initialCreate?: boolean }) {
  const [selectedId, setSelectedId] = useState(profiles[0]?.id ?? "");
  const [draft, setDraft] = useState<BlockProfile | null>(initialCreate || !profiles.length ? freshProfile() : null);
  const [query, setQuery] = useState(""); const [siteInput, setSiteInput] = useState(""); const [error, setError] = useState("");
  const current = draft ?? profiles.find((item) => item.id === selectedId) ?? null;
  const visibleApps = useMemo(() => apps.filter((app) => app.displayName.toLowerCase().includes(query.toLowerCase())).slice(0, 40), [apps, query]);
  const edit = (next: BlockProfile) => setDraft({ ...next, updatedAt: new Date().toISOString() });
  const toggleApp = (app: AppTarget) => { if (!current) return; const selected = current.targets.apps.some((item) => item.id === app.id); edit({ ...current, targets: { ...current.targets, apps: selected ? current.targets.apps.filter((item) => item.id !== app.id) : [...current.targets.apps, app] } }); };
  const addSite = () => { if (!current) return; try { const hostname = normalizeHostname(siteInput); if (current.targets.sites.some((site) => site.hostname === hostname)) throw new Error("That domain is already selected"); const site: SiteTarget = { id: crypto.randomUUID(), hostname, includeSubdomains: true }; edit({ ...current, targets: { ...current.targets, sites: [...current.targets.sites, site] } }); setSiteInput(""); setError(""); } catch (e) { setError(e instanceof Error ? e.message : "Invalid domain"); } };
  const addBrowserDomain = (hostname: string) => { if (!current || current.targets.sites.some((site) => site.hostname === hostname)) return; edit({ ...current, targets: { ...current.targets, sites: [...current.targets.sites, { id: crypto.randomUUID(), hostname, includeSubdomains: true }] } }); };
  return <>
    <header className="page-header"><div><p className="eyebrow">Reusable rules</p><h1>Block lists</h1><p>Choose exactly what should stay out of reach.</p></div><button className="button primary" onClick={() => { const next = freshProfile(); setSelectedId(next.id); setDraft(next); }}><Plus size={18}/>New list</button></header>
    <div className="blocks-layout"><aside className="profile-rail" aria-label="Block lists">{profiles.map((profile) => <button key={profile.id} className={`profile-tile ${current?.id === profile.id ? "selected" : ""}`} onClick={() => { setSelectedId(profile.id); setDraft(null); }}><strong>{profile.name}</strong><span>{profile.targets.apps.length + profile.targets.sites.length} items</span></button>)}</aside>
      <section className="panel editor-panel">{current ? <>
        <div className="editor-header"><label className="title-input"><span className="sr-only">Block list name</span><input value={current.name} onChange={(e) => edit({ ...current, name: e.target.value })}/></label><span className="target-count">{current.targets.apps.length + current.targets.sites.length} selected</span></div>
        <div className="tabs" role="tablist"><button className="active" role="tab" aria-selected="true"><AppWindow size={17}/>Applications</button><span/><button role="tab" aria-selected="false"><Globe2 size={17}/>Websites below</button></div>
        <label className="search-box"><Search size={17}/><span className="sr-only">Search open applications</span><input placeholder="Search open applications" value={query} onChange={(e) => setQuery(e.target.value)}/>{query && <button onClick={() => setQuery("")} aria-label="Clear search"><X size={15}/></button>}</label>
        <div className="app-picker">{visibleApps.map((app) => { const selected = current.targets.apps.some((item) => item.id === app.id); return <button key={app.id} className={`app-choice ${selected ? "selected" : ""}`} onClick={() => toggleApp(app)}><span className="app-glyph">{app.displayName.slice(0, 1).toUpperCase()}</span><span><strong>{app.displayName}</strong><small>{app.executablePath ?? "Microsoft Store app"}</small></span><span className="choice-check">{selected && <Check size={15}/>}</span></button>; })}</div>
        <div className="site-section"><div><h3>Websites</h3><p>Root domains and all subdomains will be blocked.</p></div><div className="site-add"><label><span className="sr-only">Website domain</span><input placeholder="youtube.com" value={siteInput} onChange={(e) => setSiteInput(e.target.value)} onKeyDown={(e) => e.key === "Enter" && addSite()} aria-describedby="site-error"/></label><button className="button secondary" onClick={addSite}><Plus size={17}/>Add</button></div>{error && <p id="site-error" className="form-error">{error}</p>}
          {browserDomains.length > 0 && <div className="browser-suggestions"><span>From your browser</span>{browserDomains.filter((domain) => !current.targets.sites.some((site) => site.hostname === domain)).map((domain) => <button key={domain} onClick={() => addBrowserDomain(domain)}><Plus size={13}/>{domain}</button>)}</div>}
          <div className="site-chips">{current.targets.sites.map((site) => <span className="site-chip" key={site.id}><Globe2 size={15}/>{site.hostname}<button aria-label={`Remove ${site.hostname}`} onClick={() => edit({ ...current, targets: { ...current.targets, sites: current.targets.sites.filter((item) => item.id !== site.id) } })}><Trash2 size={14}/></button></span>)}</div>
        </div>
        <div className="editor-actions"><p>Critical Windows processes never appear here.</p><button className="button primary" disabled={!current.name.trim() || (!current.targets.apps.length && !current.targets.sites.length)} onClick={async () => { await onSave(current); setDraft(null); setSelectedId(current.id); }}>Save block list</button></div>
      </> : <p>Select or create a block list.</p>}</section>
    </div>
  </>;
}

function freshProfile(): BlockProfile { const now = new Date().toISOString(); return { id: crypto.randomUUID(), name: "My focus list", targets: { apps: [], sites: [] }, createdAt: now, updatedAt: now }; }
