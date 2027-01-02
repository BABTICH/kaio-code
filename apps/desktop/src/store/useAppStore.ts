import { create } from "zustand";

export type DaemonStatus = "disconnected" | "ready" | "error";

export interface AdapterSummary {
  id: string;
  displayName: string;
  transport: string;
  status: "planned" | "ready";
}

interface AppState {
  daemonStatus: DaemonStatus;
  activeProject: string;
  adapters: AdapterSummary[];
  setDaemonStatus: (status: DaemonStatus) => void;
  setActiveProject: (project: string) => void;
}

export const useAppStore = create<AppState>((set) => ({
  daemonStatus: "disconnected",
  activeProject: "No project selected",
  adapters: [
    {
      id: "codex-app-server",
      displayName: "Codex App Server",
      transport: "Native app-server protocol over stdio",
      status: "planned",
    },
    {
      id: "acp",
      displayName: "Agent Client Protocol (ACP)",
      transport: "Rust ACP client over stdio",
      status: "planned",
    },
  ],
  setDaemonStatus: (daemonStatus) => set({ daemonStatus }),
  setActiveProject: (activeProject) => set({ activeProject }),
}));
