import { useState } from "react";
import { CheckCircle2, Download, Info, LoaderCircle, Moon, PanelTop, ShieldCheck, Sun } from "lucide-react";
import { brand } from "../brand";

export function SettingsPage({ theme, engineHealthy, onTheme, onInstallEngine }: { theme: "dark" | "light"; engineHealthy: boolean; onTheme: (theme: "dark" | "light") => void; onInstallEngine: () => Promise<void> }) {
  const [installing, setInstalling] = useState(false);
  const installEngine = async () => {
    if (installing) return;
    setInstalling(true);
    try {
      await onInstallEngine();
    } finally {
      window.setTimeout(() => setInstalling(false), 3000);
    }
  };
  return <><header className="page-header"><div><p className="eyebrow">Preferences and health</p><h1>Settings</h1><p>Control appearance and review protection coverage.</p></div></header><div className="settings-stack">
    <section className="panel settings-section"><div className="settings-title"><span><Sun size={20}/></span><div><h2>Appearance</h2><p>Focused dark is the default.</p></div></div><div className="segmented"><button className={theme === "dark" ? "selected" : ""} onClick={() => onTheme("dark")}><Moon size={17}/>Dark</button><button className={theme === "light" ? "selected" : ""} onClick={() => onTheme("light")}><Sun size={17}/>Light</button></div></section>
    <section className="panel settings-section"><div className="settings-title"><span><ShieldCheck size={20}/></span><div><h2>Enforcement engine</h2><p>{engineHealthy ? "Running locally with no cloud data." : installing ? "Approve the Windows administrator prompt to finish setup." : "Not running—real applications will not be blocked."}</p></div></div>{engineHealthy ? <span className="health-pill healthy"><span/>Ready</span> : <button className="button primary" disabled={installing} onClick={() => void installEngine()}>{installing ? <LoaderCircle className="spin" size={17}/> : <ShieldCheck size={17}/>} {installing ? "Waiting for approval…" : "Install engine"}</button>}</section>
    <section className="panel settings-section"><div className="settings-title"><span><PanelTop size={20}/></span><div><h2>Browser extensions</h2><p>Required in every Chrome, Edge, or Firefox profile you want protected.</p></div></div><button className="button secondary">Open setup guide</button></section>
    <section className="panel settings-section"><div className="settings-title"><span><Download size={20}/></span><div><h2>Updates</h2><p>Checks happen only when you ask.</p></div></div><button className="button secondary"><CheckCircle2 size={17}/>Check for updates</button></section>
    <section className="about-row"><Info size={17}/><span>{brand.name} prototype · v0.1.0 · GPL-3.0</span></section>
  </div></>;
}
