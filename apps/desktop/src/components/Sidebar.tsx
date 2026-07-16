import { Activity, Blocks, CalendarClock, LayoutDashboard, Settings } from "lucide-react";
import { Logo } from "./Logo";

export type View = "dashboard" | "blocks" | "schedules" | "activity" | "settings";
const links: Array<{ id: View; label: string; icon: typeof Activity }> = [
  { id: "dashboard", label: "Dashboard", icon: LayoutDashboard },
  { id: "blocks", label: "Block lists", icon: Blocks },
  { id: "schedules", label: "Schedules", icon: CalendarClock },
  { id: "activity", label: "Activity", icon: Activity },
  { id: "settings", label: "Settings", icon: Settings },
];

export function Sidebar({ view, onChange }: { view: View; onChange: (view: View) => void }) {
  return <aside className="sidebar">
    <Logo />
    <nav aria-label="Primary navigation">
      {links.map(({ id, label, icon: Icon }) => <button key={id} className={`nav-item ${view === id ? "active" : ""}`} onClick={() => onChange(id)} aria-current={view === id ? "page" : undefined}>
        <Icon size={19} aria-hidden="true" /><span>{label}</span>
      </button>)}
    </nav>
    <div className="privacy-note"><ShieldTiny /> <span>Local-only<br/><small>No account or telemetry</small></span></div>
  </aside>;
}

function ShieldTiny() { return <svg aria-hidden="true" viewBox="0 0 24 24" width="18" height="18"><path d="M12 3 5 6v5c0 4.7 2.8 8.8 7 10 4.2-1.2 7-5.3 7-10V6l-7-3Z" fill="none" stroke="currentColor" strokeWidth="2"/></svg> }
