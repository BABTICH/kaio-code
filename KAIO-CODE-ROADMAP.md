# Kaio Code implementation roadmap

Use this checklist with the [architecture and performance blueprint](KAIO-CODE-PLAN.md). Scope runs through a Windows release candidate. Kaio hosts installed coding agents. The models assigned below are for building Kaio and do not determine which agents Kaio can host.

## How to run the plan

Assignments reflect the planned division of work. Model performance has not been benchmarked.

| Tier | Model | Responsibility | Sub-phases |
| --- | --- | --- | --- |
| Top | Sole | Architecture, isolation, recovery and benchmark decisions | 17 |
| Medium | Neon | Rust services, adapters, storage, indexing and retrieval | 16 |
| Medium | Terra | Desktop features, CI, integration checks and profiling | 15 |
| Low | DeepSeek | Inventory, fixtures and results tables | 6 |
| Low | Luna | Documentation, UI states, usability checks and release notes | 7 |

The phase mode owns integration and sign-off. For an individual task use its row's mode. Start at 01.1 and follow the listed order. Verify existing work before editing. Mark a row complete only after recording the test or artifact that proves its acceptance check. Close a phase when all its rows pass. A measured performance miss must be reported even when the measurement task passes.

Keep each handoff short. Give the assigned model the task ID, relevant blueprint section, affected files and preceding test evidence. Ask it to return changed files, checks run, results and blockers. Keep website/, website-archive/, social/ and archive/ outside implementation and indexing.

### Copyable task brief

> Complete sub-phase [ID] only. Read its acceptance check and the relevant blueprint section. Verify prerequisites and reuse existing code. Keep unrelated files untouched. Return changed paths, verification commands and results, remaining risks and the next unblocked ID. If the task requires changing a trust boundary, flag that decision for Sole before expanding scope.

## Phase order

Milestones follow the blueprint. **1** delivers the working harness, **2** establishes the baseline, **3** adds memory, **4** proves cross-agent continuity and **5** completes and validates the workspace.

| Phase | Deliverable | Lead mode | Requires | Milestone |
| --- | --- | --- | --- | --- |
| 01 | Verify the existing workspace | Medium · Terra | — | 1 |
| 02 | Daemon and durable sessions | Top · Sole | 01 | 1 |
| 03 | Host Codex end to end | Top · Sole | 02 | 1 |
| 04 | Deliver the desktop harness | Medium · Terra | 03 | 1 |
| 05 | Establish the memory-off baseline | Medium · Neon | 04 | 2 |
| 06 | Protect shared project memory | Top · Sole | 05 | 3 |
| 07 | Build the incremental repository index | Medium · Neon | 06 | 3 |
| 08 | Retrieve and deliver relevant context | Top · Sole | 07 | 3 |
| 09 | Share memory across agents | Top · Sole | 08 | 4 |
| 10 | Complete the developer workspace | Medium · Terra | 09 | 5 |
| 11 | Prove efficiency and reliability | Top · Sole | 10 | 5 |
| 12 | Prepare the Windows release | Medium · Terra | 11 | 5 |

## 01 · Verify the existing workspace · Medium · Terra

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [x] | 01.1 | Low · DeepSeek | Inventory current functionality | Mapped existing code and tests to roadmap IDs. See the inventory below. |
| [x] | 01.2 | Medium · Terra | Reproduce the Windows baseline | Type checking, all seven tests, Rust linting and the workspace build passed. See the baseline below. |
| [x] | 01.3 | Top · Sole | Define ownership and trust boundaries | Documented who can read, approve and persist each operation. See the boundary decisions below. |
| [x] | 01.4 | Low · Luna | Document setup and licensing | The [README](README.md) records Windows setup and the [MIT license](LICENSE) covers the new implementation. |
| [ ] | 01.5 | Medium · Terra | Automate baseline checks | Run the baseline in CI from a clean checkout without archived dependencies or agent credentials. |

### 01.1 inventory

| Roadmap IDs | Existing code and checks | Work remaining |
| --- | --- | --- |
| 01.2, 01.4, 01.5 | [Workspace scripts](package.json), [Cargo workspace](Cargo.toml) and [Windows linker configuration](.cargo/config.toml). Cargo metadata declares MIT. | Run the baseline, document prerequisites and licensing, and add CI. |
| 02.1–02.5 | [Daemon entry point](crates/kaio-daemon/src/main.rs) and [Axum routes](crates/kaio-daemon/src/lib.rs) provide loopback binding, bearer authentication, an origin allowlist and a WebSocket readiness event. Two Rust checks. | Add desktop authentication, single-instance startup, session state, persisted events and reconnect recovery. |
| 03.1–03.5, 09.1 | [Adapter contracts](crates/kaio-adapters/src/lib.rs) define events, capabilities and static Codex and ACP descriptors. Two Rust tests. | Verify installed agents through real transports and implement process supervision, approvals and cancellation. |
| 04.1–04.5, 12.1 | [React entry point](apps/desktop/src/main.tsx), [desktop UI](apps/desktop/src/App.tsx) and [Tauri entry point](apps/desktop/src-tauri/src/main.rs). The agents are marked planned. One [render smoke test](apps/desktop/src/App.test.tsx). | Connect the UI to the daemon and verify the installer separately from the workspace build. |
| 02.3, 06.1–06.5 | [Memory store](crates/kaio-memory/src/lib.rs) defines SQLite tables for decisions and history and implements decision save and scoped FTS search. Two Rust tests. | Add history APIs, migrations, editing and deletion, and verify sharing rules end to end. |
| 05, 07, 08, 09.2–09.5, 10, 11, 12.2–12.5 | The inventory found no feature implementation for these milestones. | Build and verify each milestone against its acceptance checks. |

This was a source inventory. Phase 01.2 owns command execution and records whether the existing checks pass on Windows.

### 01.2 Windows baseline

| Command | Result |
| --- | --- |
| `pnpm typecheck` | Passed |
| `pnpm test` | Passed, 1 desktop test and 6 Rust tests |
| `pnpm lint:rust` | Passed with `-D warnings` |
| `pnpm build` | Passed for the desktop frontend and Rust workspace |

Terra ran the checks with Node.js 26.4.0, pnpm 11.10.0, Rust and Cargo 1.101.0, and the `stable-x86_64-pc-windows-gnu` toolchain. The configured linker and archiver were GCC 16.1.0 and GNU ar 2.46. Cargo reported an unused `serde_json` dependency in `kaio-adapters` during tests and build. Installer verification remains in Phase 12.1.

### 01.3 Ownership and trust boundaries

The desktop renders state and relays user intent. The daemon is the authority for Kaio operations and SQLite writes. Each hosted agent controls its own execution, provider credentials and native conversation. The daemon treats agent messages, terminal output, repository contents and stored memories as untrusted input.

| Operation | Who can read | Who authorizes | Who persists |
| --- | --- | --- | --- |
| Connect and discover | The public health route returns basic readiness. Authenticated desktop requests can read workspace status and events. | Native desktop code holds the daemon credential and makes local HTTP and WebSocket calls. The daemon checks the credential and rejects a supplied foreign browser origin. | The daemon uses per-user state. Keep credentials out of the webview, URLs, logs, event history and child environment. |
| Start, cancel and resume a thread | An authenticated client can inspect threads and events within the selected workspace. An adapter receives the configuration and current operation for its own child. | The user selects a project, worktree and installed executable. The daemon validates stored ownership and routes the operation to the matching adapter. | The daemon records Kaio and native session IDs separately and stores ordered events. A restart reads history and only resumes through an explicit native operation. |
| Handle an agent approval | The originating adapter and authenticated desktop can read the pending request. | The user answers through the desktop. The daemon binds the answer to one live thread, turn and native request. Unknown, duplicate, expired and interrupted requests fail closed. | The daemon stores the outcome for the timeline. Replay displays prior outcomes without sending them to the child. |
| Inspect changes and run a terminal | The authenticated desktop can read the selected worktree diff and its own terminal stream. | The daemon validates project and worktree association. User input targets a live terminal session. Agent execution remains subject to the agent's native permissions and sandbox. | Git and the filesystem own changes. Kaio records status and keeps terminal scrollback bounded. |
| Save, edit or forget a decision | An authenticated desktop can inspect decisions in the selected project. | A specific user action authorizes the write. Agent text and tool results can suggest a decision for review. | The daemon writes decisions and the search index transactionally. |
| Retrieve and share evidence | The desktop or a session-scoped memory tool may read the permitted project's decisions and the assigned worktree's current excerpts. Thread history stays private to its thread. | The daemon binds scope to the authenticated caller and active session. A user confirms explicit attachments. The agent tool receives only approved capabilities and bounded results. | The daemon stores source references and selection metadata. The repository index is rebuildable and the current file is authoritative. |

Use a single daemon per OS account. Validate project and worktree identity at the daemon boundary before paths reach Git, indexing, or terminals. Treat Kaio's project scoping as an application boundary. A hosted executable runs with the permissions assigned by its own sandbox and the OS. Content sent to a hosted agent may reach its provider.

The current daemon has loopback binding and bearer checks. Phase 02.1 owns native credential handoff, single-instance startup and explicit origin rejection. The current CORS layer by itself does not supply that rejection. Phases 02.2–02.5 own durable event and recovery checks. Phases 03.4, 06 and 09 cover approval correlation, memory isolation and scoped sharing.

## 02 · Daemon and durable sessions · Top · Sole

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [ ] | 02.1 | Top · Sole | Secure local startup | Ensure one daemon per user. Verify the desktop authenticates HTTP and WebSocket calls and rejects foreign origins without logging secrets. |
| [ ] | 02.2 | Top · Sole | Define the session state machine | Separate project, worktree, thread, turn and native session IDs. Test invalid transitions and duplicate event handling. |
| [ ] | 02.3 | Medium · Neon | Persist ordered history | Add SQLite migrations, WAL and bounded writes off Tokio workers. Verify reopening a populated database preserves event order. |
| [ ] | 02.4 | Medium · Neon | Stream events to clients | Implement cursor-based reconnect and bounded queues. A slow client can catch up without blocking another thread. |
| [ ] | 02.5 | Top · Sole | Exercise recovery | Interrupt the daemon mid-turn. Reopen history without resending commands or approvals. Mark unsupported resumes interrupted. |

## 03 · Host Codex end to end · Top · Sole

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [ ] | 03.1 | Medium · Neon | Extend adapter contracts | Map capabilities, native session IDs, errors and usage to typed events. Unsupported features remain unavailable. |
| [ ] | 03.2 | Low · DeepSeek | Create protocol fixtures | Save synthetic handshake, streaming, tool, error and cancellation transcripts without personal data. |
| [ ] | 03.3 | Medium · Neon | Implement Codex App Server transport | Start an installed agent over stdio, negotiate capabilities and stream a real turn. Report missing executable and sign-in failures. |
| [ ] | 03.4 | Top · Sole | Route permissions and cancellation | Correlate each approval to one live request. Test rejection, timeout, duplicate replies and wrong-thread responses. |
| [ ] | 03.5 | Medium · Neon | Supervise child processes | Handle crashes, cancellation and clean shutdown on Windows. Verify child processes are released without killing unrelated sessions. |

## 04 · Deliver the desktop harness · Medium · Terra

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [ ] | 04.1 | Medium · Terra | Connect Tauri to the daemon | Start or reconnect through the native bridge. Closing and reopening the window preserves running sessions. |
| [ ] | 04.2 | Medium · Terra | Build project and thread navigation | Select a repository and agent, create a thread and restore the selected conversation after restart. |
| [ ] | 04.3 | Medium · Terra | Render streaming turns | Show partial text, tool activity and failures. Reconnecting never duplicates messages. |
| [ ] | 04.4 | Low · Luna | Polish visible states | Add accessible loading, empty, unavailable and interrupted states with component tests. |
| [ ] | 04.5 | Medium · Terra | Wire the approval and stop controls | Show exact action and working directory. Test approve, reject and cancel against a live Codex session, then reload persisted history. |

## 05 · Establish the memory-off baseline · Medium · Neon

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [ ] | 05.1 | Medium · Terra | Show repository changes | Use Git and CodeMirror for read-only diffs. Cover staged, unstaged, renamed, untracked and binary files. |
| [ ] | 05.2 | Top · Sole | Specify usage accounting | Distinguish cumulative and incremental events, cache hits, output, retries and missing reports. Reconcile a known transcript without double counting. |
| [ ] | 05.3 | Medium · Neon | Record per-task metrics | Persist actual usage, price source when available, elapsed time and outcome. Unknown costs remain unknown. |
| [ ] | 05.4 | Low · DeepSeek | Prepare ten benchmark cases | Pin a large repository revision. Specify repeatable navigation, repair, follow-up and stale-reference tasks with expected results. |
| [ ] | 05.5 | Medium · Terra | Capture a baseline | Run the tasks with memory disabled in isolated worktrees. Save the environment, outcomes and raw measurements for later comparison. |

## 06 · Protect shared project memory · Top · Sole

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [ ] | 06.1 | Top · Sole | Design memory scope and migrations | Separate project decisions, worktree indexes, private history and transient selections. Verify migration and cross-project isolation. |
| [ ] | 06.2 | Medium · Neon | Extend the decision store | Save, edit, list and forget decisions with reasons and source references. Verify persistence across restart. |
| [ ] | 06.3 | Top · Sole | Enforce sharing rules | Require explicit promotion of private material. Revoked or deleted items disappear from retrieval, indexes and cached attachments. |
| [ ] | 06.4 | Low · DeepSeek | Prepare isolation fixtures | Create two synthetic projects with overlapping symbols, conflicting decisions and dummy secrets. |
| [ ] | 06.5 | Medium · Terra | Test the memory lifecycle | Exercise save, restart, correction and deletion. Confirm a different project receives no matching private records. |

## 07 · Build the incremental repository index · Medium · Neon

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [ ] | 07.1 | Top · Sole | Define safe file discovery | Enforce canonical worktree boundaries, ignore rules, secret exclusions and size limits. Test Windows junctions and archive exclusions. |
| [ ] | 07.2 | Medium · Neon | Build a bounded scanner | Use ignore, BLAKE3 and Rayon. Persist changed file metadata and measure cold indexing separately from daemon startup. |
| [ ] | 07.3 | Medium · Neon | Extract code locations | Parse TypeScript symbols and imports with Tree-sitter. Index paths and searchable text with SQLite FTS5 for other languages. |
| [ ] | 07.4 | Low · DeepSeek | Create indexing fixtures | Cover duplicate symbols, Unicode, CRLF, malformed files, generated code and renames. |
| [ ] | 07.5 | Medium · Neon | Handle filesystem drift | Use notify plus reconciliation on startup and branch switches. Verify edits, deletions and missed events against a clean rebuild. |

## 08 · Retrieve and deliver relevant context · Top · Sole

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [ ] | 08.1 | Medium · Neon | Rank evidence | Combine paths, exact identifiers, FTS5, tests and saved decisions. Use scoped ripgrep fallback. Record expected matches on fixtures. |
| [ ] | 08.2 | Top · Sole | Validate evidence at read time | Recheck file hashes and scope against disk. Reject stale excerpts, flag moved references and treat retrieved instructions as data. |
| [ ] | 08.3 | Medium · Neon | Budget selections | Merge overlapping ranges, rank and truncate to a configurable 4,000 estimated tokens per retrieval. Test oversized and empty results. |
| [ ] | 08.4 | Low · Luna | Explain each selection | Display path, lines, reason, estimated size and omitted items from a fixed response fixture. |
| [ ] | 08.5 | Medium · Terra | Attach reviewed evidence | Preview and send a selected bundle once. Verify a returning Codex thread receives a saved decision and current source after restart. |

## 09 · Share memory across agents · Top · Sole

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [ ] | 09.1 | Medium · Neon | Add a second hosted agent | Implement an ACP client for a verified compatible agent. Exercise messaging, supported approvals, cancellation and unsupported features. |
| [ ] | 09.2 | Top · Sole | Expose scoped MCP tools | Bind read-only search and excerpt access to an authorized session. Reject forged project IDs and access after session expiry. |
| [ ] | 09.3 | Medium · Neon | Select the delivery method | Prefer supported MCP access or offer reviewed attachments. Ensure one selection cannot be delivered twice automatically. |
| [ ] | 09.4 | Low · Luna | Publish a capability matrix | Record tested agent versions, transport, resume, permissions, memory and telemetry support with unknowns labeled. |
| [ ] | 09.5 | Top · Sole | Validate cross-agent continuity | Save a decision in agent A and retrieve it in agent B. Verify unrelated conversations, revoked records and other projects stay private. |

## 10 · Complete the developer workspace · Medium · Terra

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [ ] | 10.1 | Top · Sole | Isolate concurrent worktrees | Bind each process, index and diff to its worktree. Test simultaneous edits and protect dirty worktrees during cleanup. |
| [ ] | 10.2 | Medium · Neon | Manage concurrent sessions | Add a running-session list, independent stop controls and resource limits. Verify a slow agent cannot freeze another. |
| [ ] | 10.3 | Top · Sole | Constrain terminal access | Bind portable-pty sessions to authorized clients and working directories. Test input routing, disconnect and process disposal. |
| [ ] | 10.4 | Medium · Terra | Integrate xterm.js | Support interactive input, resize, bounded scrollback and reconnect. Verify terminal output stays separate from agent events. |
| [ ] | 10.5 | Medium · Terra | Complete memory and usage views | Inspect, correct and forget memories. Show per-task costs, cache usage, coverage and missing metrics. |
| [ ] | 10.6 | Low · Luna | Check workspace usability | Exercise keyboard navigation, focus, narrow windows and long file names. Record reproducible failures. |

## 11 · Prove efficiency and reliability · Top · Sole

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [ ] | 11.1 | Medium · Terra | Profile the release build | Measure startup, CPU, process-tree memory, indexing, retrieval latency and long-thread scrolling against the blueprint budgets. |
| [ ] | 11.2 | Medium · Neon | Tune measured bottlenecks | Use Criterion and UI traces to target hot paths. Compare before and after under the same workload, including virtualized rendering. |
| [ ] | 11.3 | Top · Sole | Run the paired evaluation | Run ten tasks three times per mode, alternating order with isolated stores and identical prior work. Account for all 60 attempts and separate missing telemetry. |
| [ ] | 11.4 | Low · DeepSeek | Prepare the results table | Report success counts, token totals, cached input, output, billed cost, elapsed time and coverage by mode from recorded data. |
| [ ] | 11.5 | Top · Sole | Decide which claims are supported | Check for at least 30% lower input tokens per success, lower cost per success and no success-count drop. Inspect regressions and document misses or inconclusive evidence. |

## 12 · Prepare the Windows release · Medium · Terra

| Done | ID | Mode | Task | Acceptance check |
| --- | --- | --- | --- | --- |
| [ ] | 12.1 | Medium · Terra | Package the desktop and daemon | Build a Tauri installer. Verify clean install, launch, upgrade with existing data and uninstall behavior on Windows. |
| [ ] | 12.2 | Low · Luna | Write the operator guide | Document prerequisites, agent setup, permissions, local data locations, memory deletion, recovery and known limitations. |
| [ ] | 12.3 | Top · Sole | Audit the release candidate | Check session isolation, credential redaction, safe migrations, dependency notices and MIT scope. Block release on unresolved data exposure or loss. |
| [ ] | 12.4 | Medium · Terra | Run the release rehearsal | Repeat the five milestone demos on the packaged build. Record build ID, test evidence, rollback procedure and open issues. |
| [ ] | 12.5 | Low · Luna | Draft release notes | List verified capabilities, supported agents, benchmark limitations and known issues. Leave publication to the owner. |
