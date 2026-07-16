import { Check, ChevronRight, Globe2, LockKeyhole, ShieldCheck } from "lucide-react";
import { brand } from "../brand";
import { isNativeRuntime } from "../lib/api";

export function Onboarding({ onComplete }: { onComplete: () => void }) {
  const native = isNativeRuntime();
  return <div className="onboarding-shell">
    <main className="onboarding-card">
      <div className="hero-lock" aria-hidden="true"><LockKeyhole size={34}/></div>
      <p className="eyebrow">Welcome to {brand.name}</p>
      <h1>Protect your attention,<br/>on your terms.</h1>
      <p className="onboarding-copy">Create strict focus sessions that keep distracting apps and sites out of reach until your chosen time.</p>
      <div className="setup-list">
        <Setup icon={ShieldCheck} title={native ? "Engine check" : "Preview mode"} detail={native ? "Service health will be verified before a session can start." : "This browser preview cannot block real applications."} pending={!native} />
        <Setup icon={Globe2} title="Browser extension" detail="Connect Chrome, Edge, or Firefox after setup." pending />
        <Setup icon={Check} title="Private by design" detail="Your rules never leave this computer." />
      </div>
      <button className="button primary full" onClick={onComplete}>Set up my first block list <ChevronRight size={18}/></button>
      <p className="fine-print">Administrator access can still override personal focus software. Critical Windows processes are always protected.</p>
    </main>
  </div>;
}

function Setup({ icon: Icon, title, detail, pending = false }: { icon: typeof Check; title: string; detail: string; pending?: boolean }) {
  return <div className="setup-row"><span className={`setup-icon ${pending ? "pending" : ""}`}><Icon size={19}/></span><div><strong>{title}</strong><p>{detail}</p></div></div>;
}
