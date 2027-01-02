# Kaio Code

**Any agent. One memory.**

Kaio Code is a local-first desktop harness for existing coding agents. Developers can run agents, review changes and carry project knowledge across sessions, even when they switch agents. The primary engineering goal is to reduce the cost of rediscovering code in large repositories while preserving task quality.

This is the design for a fresh implementation. Target Windows first. The [MIT license](LICENSE) covers the new implementation, started on January 1, 2027. The existing website and archived projects retain their original terms. Keep the website independent of the new build.

## The product boundary

Kaio owns projects, threads, process supervision, approvals, Git views, memory and usage reporting. Each hosted agent owns its authentication, model calls, reasoning loop, tool execution and internal context. Kaio has no built-in coding agent or model router.

For example, a developer saves a decision in a Claude Code thread that retries belong in the HTTP client. Later, a Codex thread about duplicate billing requests can retrieve that decision and the current retry implementation. Codex starts its own session. Kaio shares only the selected, project-scoped evidence.

## Architecture

One independently running Rust daemon serves a thin desktop client. Keep the daemon modules in one process. Hosted agents run as separate child processes.

```text
Tauri 2 desktop (React + TypeScript)       Future CLI / web client
                  |                                   |
                  +------- authenticated local API ---+
                                      |
                           kaio-daemon (Rust)
                                      |
              +-----------------------+----------------------+
              |                       |                      |
       Projects and threads    Memory and context    Git, worktrees, PTY
       Events and approvals    Index and retrieval   Diffs and terminal
              |                       |
        Agent adapters          SQLite + FTS5
              |
       Codex App Server / ACP / agent-specific RPC
              |
       Installed coding agents <---- scoped MCP memory tools
```

### Session lifecycle

1. The desktop connects to the per-user daemon or starts it. Bind to loopback, verify the client and restrict browser origins. Keep credentials out of the webview and logs.
2. Select a project, worktree and installed agent. The adapter reports support for cancellation, resume, approvals, memory access and usage reporting.
3. Store a Kaio thread ID separately from the agent's session ID. Stream ordered events to the UI. Preserve native approval requests and route each response to its originating agent.
4. Batch small output chunks, bound queues and persist milestones in SQLite. Reconnect using the last acknowledged event sequence. Never replay commands or approvals on reconnect.
5. Closing a window can leave a session running. On daemon restart, resume only through a supported agent operation. Otherwise show the thread as interrupted with its history available.

### Agent integrations

| Order | Integration | Transport |
| --- | --- | --- |
| 1 | [Codex App Server](https://developers.openai.com/codex/app-server/) | Native app-server protocol over stdio |
| 2 | [Agent Client Protocol](https://agentclientprotocol.com/libraries/rust) | Rust ACP client over stdio for compatible agents |
| 3 | OpenCode, Pi, Claude Code and others | Use verified ACP support or a dedicated API, RPC or SDK adapter |

Normalize messages, tool activity, patches, approvals, usage, errors and completion. Keep protocol details inside each adapter. Display unavailable metrics as unknown. A terminal transcript alone cannot establish token use or permission state.

## Technology decisions

| Area | Choice | Purpose |
| --- | --- | --- |
| Core | Stable Rust, Cargo workspace | Daemon, adapters, indexing and persistence |
| Runtime | Tokio, Axum, Tower, Serde | Child processes, local HTTP commands and WebSocket events |
| Diagnostics | tracing, thiserror, Clap | Structured diagnostics, typed failures and daemon commands |
| Persistence | rusqlite, SQLite WAL, FTS5 | Local thread history, decisions and ranked text search |
| Indexing | ignore, notify, BLAKE3, Tree-sitter, Rayon | Respect ignore rules, detect changes, parse symbols and bound CPU work |
| Live search | ripgrep | Search current files when the index misses |
| Desktop | Tauri 2, React, TypeScript, Vite, pnpm | Native shell and shared interface |
| Interface | Tailwind CSS, Lucide, Zustand, TanStack Virtual | Styling, state and long conversation lists |
| Developer tools | Git CLI, CodeMirror 6, portable-pty, xterm.js | Worktrees, diffs, code viewing and terminals |
| Tests | Cargo tests, Criterion, Vitest | Adapter fixtures, performance benchmarks and UI behavior |

Start with Cargo crates for the daemon, adapters and memory plus one Tauri application. Add dependencies when their feature ships. Keep parsing and blocking database work off Tokio's async workers. Defer Blood, embeddings, graph storage and external database services until measurements justify revisiting them.

## Shared memory engine

| Layer | Persistence and scope |
| --- | --- |
| Project decisions | Explicitly saved conventions, reasons and source references shared within an authorized project |
| Repository index | Rebuildable symbols, paths, imports, line ranges and file hashes for each worktree |
| Thread history | Agent-specific events and outcomes, private to the thread by default |
| Working context | Temporary selections for the current request with an estimated token cost |

### Retrieval path

1. Resolve the authorized project and worktree. Exclude secrets, ignored paths, generated files and archives. Treat source text and retrieved memories as data, never as tool permissions.
2. Index changed files in bounded batches. Reconcile missed watcher events on startup and branch changes. Begin with TypeScript symbol parsing and plain-text fallback for other languages.
3. Rank exact identifiers, paths, full-text matches and relevant saved decisions. Verify excerpts against files on disk, including uncommitted changes. Flag outdated decision references for review.
4. Merge overlapping ranges and fit the evidence into a configurable allowance. Start with 4,000 estimated tokens per retrieval. Show sources, reasons and estimated size. Allow inspection, correction and deletion.
5. Expose scoped search and read operations through MCP where supported. Otherwise offer an explicit context attachment for the user to review. Avoid sending duplicate evidence through both paths.

Kaio controls what its memory engine supplies. Agents may independently reread files or compress history. Measure the entire task before claiming savings.

## Delivery sequence

See the [implementation roadmap](KAIO-CODE-ROADMAP.md) for phase dependencies, model assignments and acceptance checks.

| Milestone | Done when |
| --- | --- |
| 1. Working harness | A minimal Tauri window starts a Codex thread through the daemon, streams output, handles an approval and cancellation, and reloads SQLite history after reconnecting. |
| 2. Baseline | Record per-task usage where available, inspect a Git diff and benchmark a large repository with memory off. |
| 3. Memory | Save a decision, restart, retrieve current evidence and demonstrate that deleted files, changed branches and unrelated projects cannot leak stale results. |
| 4. Cross-agent continuity | A second agent retrieves an approved decision through ACP-compatible integration or MCP. Verify that private transcripts remain isolated. |
| 5. Workspace | Add worktrees, terminal, concurrent threads, memory inspector and cost views. Profile the resource limits below. |

## Performance and token evaluation

These are provisional engineering targets. Record hardware, OS, repository revision, file count, index state and agent versions for each run.

| Metric | Initial target |
| --- | --- |
| Idle daemon / desktop memory | Under 30 MB / 150 MB, including webview processes in the desktop figure |
| Daemon ready / desktop interactive after cold launch | Under 200 ms / 1 second |
| Idle CPU | Under 0.5% averaged over one minute |
| Warm retrieval p95 / typical single-file reindex | Under 50 ms / 100 ms |
| Long-thread scrolling | 60 FPS on the reference machine |
| Returning tasks | At least 30% fewer input tokens per success, lower billed cost and no drop in success count |

Report hosted agent resources separately and also show total process-tree usage. Measure cold indexing independently from startup.

Run ten paired tasks three times each with memory off and on. Pin the agent, model, repository and acceptance tests. Give both modes the same prior tasks, reset worktrees, isolate stores and alternate run order. Include retries, failures, memory creation and tool calls. Separate cached input from uncached input. Divide total tokens and billed cost by successful tasks. Review individual regressions. Exclude missing telemetry from savings claims and report coverage.
