import { Activity, Database, FolderGit2, Plug, ShieldCheck } from "lucide-react";
import { useAppStore } from "./store/useAppStore";

const statusStyles = {
  disconnected: "border-zinc-700 bg-zinc-900 text-zinc-300",
  ready: "border-emerald-600/50 bg-emerald-950/60 text-emerald-300",
  error: "border-rose-600/50 bg-rose-950/60 text-rose-300",
} as const;

export function App() {
  const daemonStatus = useAppStore((state) => state.daemonStatus);
  const activeProject = useAppStore((state) => state.activeProject);
  const adapters = useAppStore((state) => state.adapters);

  return (
    <div className="min-h-screen bg-zinc-950 text-zinc-100">
      <header className="border-b border-zinc-800 bg-zinc-950/90 px-6 py-4">
        <div className="mx-auto flex max-w-5xl items-center justify-between gap-4">
          <div className="flex items-center gap-3">
            <div className="flex h-9 w-9 items-center justify-center rounded-lg bg-orange-500/15 text-orange-400">
              <ShieldCheck className="h-5 w-5" />
            </div>
            <div>
              <h1 className="text-lg font-semibold tracking-tight">Kaio Code</h1>
              <p className="text-xs text-zinc-400">Any agent. One memory.</p>
            </div>
          </div>
          <div
            className={`inline-flex items-center gap-2 rounded-full border px-3 py-1 text-xs font-medium ${statusStyles[daemonStatus]}`}
          >
            <Activity className="h-3.5 w-3.5" />
            <span>Daemon: {daemonStatus}</span>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-5xl space-y-6 px-6 py-8">
        <section className="grid gap-4 md:grid-cols-2">
          <div className="rounded-xl border border-zinc-800 bg-zinc-900/60 p-5">
            <div className="mb-2 flex items-center gap-2 text-sm font-medium text-zinc-200">
              <FolderGit2 className="h-4 w-4 text-orange-400" />
              <span>Active project</span>
            </div>
            <p className="text-sm text-zinc-400">{activeProject}</p>
          </div>

          <div className="rounded-xl border border-zinc-800 bg-zinc-900/60 p-5">
            <div className="mb-2 flex items-center gap-2 text-sm font-medium text-zinc-200">
              <Database className="h-4 w-4 text-orange-400" />
              <span>Shared memory engine</span>
            </div>
            <p className="text-sm text-zinc-400">
              SQLite WAL + FTS5 store ready for project-scoped decisions and thread events.
            </p>
          </div>
        </section>

        <section className="rounded-xl border border-zinc-800 bg-zinc-900/60 p-5">
          <div className="mb-4 flex items-center gap-2 text-sm font-medium text-zinc-200">
            <Plug className="h-4 w-4 text-orange-400" />
            <span>Milestone 1 adapter readiness</span>
          </div>
          <div className="grid gap-3 md:grid-cols-2">
            {adapters.map((adapter) => (
              <div
                key={adapter.id}
                className="rounded-lg border border-zinc-800 bg-zinc-950/70 p-4"
              >
                <div className="flex items-center justify-between gap-2">
                  <h2 className="text-sm font-medium text-zinc-100">{adapter.displayName}</h2>
                  <span className="rounded bg-zinc-800 px-2 py-0.5 text-[11px] uppercase tracking-wide text-zinc-400">
                    {adapter.status}
                  </span>
                </div>
                <p className="mt-1 text-xs text-zinc-400">{adapter.transport}</p>
              </div>
            ))}
          </div>
        </section>
      </main>
    </div>
  );
}
