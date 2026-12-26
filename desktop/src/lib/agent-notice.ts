// "Claude está usando Finanzas…" while an agent works, and what it changed once it stops.
import type { AgentActivity, AgentChange } from "./api";

/** Between two calls an agent thinks for a few seconds: it is still working. */
export const PAUSE = 8000;
/** `seen` is the newest change already taken; -1 before the first look. */
export interface Notice { working: string | null; who: string; pending: AgentChange[]; done: AgentChange[]; seen: number }
export const nothing: Notice = { working: null, who: "", pending: [], done: [], seen: -1 };

export function step(notice: Notice, list: AgentActivity[]): Notice {
  const all = list.flatMap(a => a.changes).sort((a, b) => a.at - b.at);
  const seen = Math.max(notice.seen, 0, ...all.map(c => c.at));
  // What happened before the app opened is not news.
  const pending = notice.seen < 0 ? [] : [...notice.pending, ...all.filter(c => c.at > notice.seen)];
  const busy = list.filter(a => a.idle < PAUSE).sort((a, b) => a.idle - b.idle)[0];
  const working = busy ? busy.agent ?? "Un agente" : null, who = working ?? notice.who;
  if (working || !pending.length) return { ...notice, working, who, pending, seen };
  return { working, who, pending: [], done: [...pending.reverse(), ...notice.done], seen };
}
