import { ShieldCheck } from "lucide-react";
import { brand } from "../brand";

export function Logo({ compact = false }: { compact?: boolean }) {
  return <div className="logo" aria-label={brand.name}>
    <span className="logo-mark" aria-hidden="true"><ShieldCheck size={20} strokeWidth={2.4} /></span>
    {!compact && <span>{brand.name}</span>}
  </div>;
}
