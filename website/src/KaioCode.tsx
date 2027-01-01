import { useEffect, useState } from 'react';
import {
  ArrowDown,
  ArrowRight,
  ArrowUp,
  ArrowUpRight,
  Menu,
  Minus,
  Pause,
  Play,
  Plus,
  X,
} from 'lucide-react';
import './kaio.css';

const repo = 'https://github.com/BABTICH/kaio-code';
const links = ['Product', 'Memory', 'Cloud', 'Architecture', 'Roadmap'];
const agentGroups = [
  {
    title: 'Frontier & Model-Lab Agents',
    agents: [
      ['claude', 'Claude Code'],
      ['codex', 'Codex CLI'],
      ['geminicli', 'Gemini CLI'],
      ['antigravity', 'Google Antigravity'],
      ['grok', 'Grok Build'],
      ['muse', 'Muse Code'],
      ['mistral', 'Mistral Vibe'],
      ['qwen', 'Qwen Code'],
      ['kimi', 'Kimi Code'],
      ['zai', 'GLM Agent'],
      ['minimax', 'MiniMax Code'],
      ['xiaomimimo', 'MiMo Code'],
      ['poolside', 'Poolside Agent CLI'],
      ['', 'Prime Agent'],
      ['deepseek', 'DeepSeek Harness (dsh)'],
    ],
  },
  {
    title: 'Open-Source Harnesses & Terminal Agents',
    agents: [
      ['opencode', 'OpenCode'],
      ['pi', 'Pi'],
      ['', 'Aider'],
      ['cline', 'Cline CLI'],
      ['openhands', 'OpenHands'],
    ],
  },
];

const steps = [
  [
    'Save a decision',
    'Working in Claude Code, you decide where retries belong. Save the reasoning and a source reference for the project.',
    'Claude Code',
    'Project decision',
    'Keep retries in the HTTP client. Retrying again in billing can send the same request twice.',
    'src/http/client.ts',
  ],
  [
    'Switch agents',
    'Later, you open a new Codex thread in the same project. Kaio checks the saved reference against the code in your current worktree.',
    'Codex',
    'New thread',
    'Why are some billing requests sent twice?',
    'Matching decision found in this project',
  ],
  [
    'Review the context',
    'Inspect the decision and current code before attaching them. The original conversation stays in its own thread.',
    'Codex',
    'Selected context',
    'The HTTP client already retries failed requests. Check the billing caller for a second retry loop.',
    '1 decision + 1 source excerpt',
  ],
];

const layers = [
  [
    'Project decisions',
    'Save a convention, why it matters and where it appears in the code. Only authorized threads in that project can retrieve it.',
  ],
  [
    'Repository index',
    'Kaio tracks paths, symbols, imports and file hashes per worktree. Before sharing an excerpt, it checks the file on disk, including uncommitted edits.',
  ],
  [
    'Thread history',
    'Each agent keeps its own session. Messages, tool activity and outcomes stay private to that thread by default.',
  ],
  [
    'Working context',
    'Inspect the sources, relevance and estimated token count for each request. Remove anything you don’t need before attaching the selection.',
  ],
];

const architecture = [
  [
    'Desktop',
    'A Tauri 2 interface brings threads, Git diffs, approvals and a terminal into one workspace. Windows comes first.',
  ],
  [
    'Local daemon',
    'One Rust process manages projects and sessions. It stores history and searches project memory locally with SQLite and FTS5.',
  ],
  [
    'Agent adapters',
    'Kaio connects to installed agents through Codex App Server, ACP or a dedicated adapter. Each agent handles its own sign-in, model calls and tools.',
  ],
];

const roadmap = [
  [
    'First Codex session',
    'Start and cancel a thread, respond to approvals and recover history after reconnecting.',
  ],
  [
    'Usage baseline',
    'Review Git diffs and measure task cost on a large repository with memory turned off.',
  ],
  [
    'Project memory',
    'Save decisions across restarts and check references when files or branches change.',
  ],
  [
    'Cross-agent handoff',
    'Retrieve approved decisions from a second agent while keeping private transcripts separate.',
  ],
  [
    'Full workspace',
    'Add concurrent threads, Git worktrees, a terminal, a memory inspector and cost views.',
  ],
];

function Brand() {
  return (
    <a className="brand" href="/">
      <img src="/kaio-fox.png" alt="" width="39" height="39" />
      Kaio Code
    </a>
  );
}

function Header() {
  const [open, setOpen] = useState(false);
  return (
    <header
      onKeyDown={(e) => {
        if (e.key === 'Escape') setOpen(false);
      }}
    >
      <div
        className="bar"
        onClick={(e) => {
          if ((e.target as Element).closest('a')) setOpen(false);
        }}
      >
        <Brand />
        <nav id="navigation" className={open ? 'open' : ''}>
          {links.map((link) => (
            <a
              key={link}
              aria-current={current === link ? 'page' : undefined}
              href={'/' + link.toLowerCase()}
            >
              {link}
            </a>
          ))}
        </nav>
        <a className="github" href={repo}>
          <img src="/github.svg" alt="" />
          GitHub <ArrowUpRight size={16} />
        </a>
        <button
          className="menu"
          aria-label="Toggle navigation"
          aria-controls="navigation"
          aria-expanded={open}
          onClick={() => setOpen(!open)}
        >
          {open ? <X /> : <Menu />}
        </button>
      </div>
    </header>
  );
}

function Walkthrough() {
  const [index, select] = useState(0);
  const [, , agent, title, text, source] = steps[index];
  return (
    <section id="product" className="split">
      <div>
        <small>How it works</small>
        <h2>Pick up where another agent left off.</h2>
        {steps.map(([name, description], i) => (
          <div className="step" key={name}>
            <button aria-pressed={index === i} onClick={() => select(i)}>
              <span>0{i + 1}</span>
              {name}
              <ArrowRight size={20} />
            </button>
            {index === i && <p>{description}</p>}
          </div>
        ))}
      </div>
      <div className="example" aria-live="polite">
        <small>Example / Billing service</small>
        <article>
          <strong>
            <img src={index ? '/codex.svg' : '/claude.svg'} alt="" />
            {agent}
          </strong>
          <small>{title}</small>
          <p>{text}</p>
          <code>{source}</code>
        </article>
        <button onClick={() => select((index + 1) % steps.length)}>
          {index === 2 ? 'Start again' : 'Next step'} <ArrowRight size={18} />
        </button>
      </div>
    </section>
  );
}

const current = links.find(
  (link) => '/' + link.toLowerCase() === location.pathname.replace(/\/+$/, ''),
);
const descriptions = [
  'Run installed agents, approve actions and review code changes in one place.',
  'Choose which project decisions to share and which conversations stay private.',
  'Kaio Cloud is a planned service for running coding agents in a dedicated workspace that stays online when your computer is off.',
  'See how the desktop, local Rust daemon and installed agents work together.',
  'Follow the Windows-first plan from a single Codex session to concurrent worktrees.',
];

function Fox({ pose }: { pose: 'sunset' | 'peek' | 'sleep' | 'run' }) {
  return <div aria-hidden="true" className={'fox ' + pose} />;
}

function Footer() {
  return (
    <footer className="site-footer">
      <div className="footer-grid">
        <div className="footer-about">
          <a href="/" className="footer-logo">
            <img src="/kaio-code.svg" alt="Kaio Code" width="665" height="85" />
          </a>
          <p>
            A local desktop workspace for coding agents.
            <br />
            In development for Windows.
          </p>
          <a className="footer-cta" href="/roadmap">
            View roadmap <ArrowRight size={16} />
          </a>
        </div>
        <div>
          <small>Explore</small>
          {links.map((link) => (
            <a key={link} href={'/' + link.toLowerCase()}>
              {link}
            </a>
          ))}
        </div>
        <div>
          <small>Project</small>
          <a href={repo}>
            GitHub <ArrowUpRight size={15} />
          </a>
          <a href={repo + '/issues'}>
            Issues <ArrowUpRight size={15} />
          </a>
          <a href={repo + '/pulls'}>
            Pull requests <ArrowUpRight size={15} />
          </a>
        </div>
      </div>
      <div className="footer-base">
        <p>© {new Date().getFullYear()} Kaio Code</p>
        <img src="/kaio-fox.png" alt="" width="148" height="148" />
        <a href="#top">
          Back to top <ArrowUp size={16} />
        </a>
      </div>
    </footer>
  );
}

function Home() {
  const [paused, setPaused] = useState(false);
  return (
    <>
      <div className={paused ? 'hero paused' : 'hero'}>
        <div className="stage" aria-hidden="true">
          <div className="sky" />
          <div className="blocks left">
            <Fox pose="sunset" />
          </div>
          <div className="blocks right" />
        </div>
        <button
          className="motion"
          aria-label={paused ? 'Resume animation' : 'Pause animation'}
          onClick={() => setPaused(!paused)}
        >
          {paused ? <Play size={16} /> : <Pause size={16} />}
        </button>
        <h1>
          Any agent.
          <svg
            className="terminal"
            aria-hidden="true"
            viewBox="0 0 18 15"
            shapeRendering="crispEdges"
          >
            <path fill="#cb3210" d="M0 2h18v13H0z" />
            <path fill="#ff5724" d="M0 0h18v13H0z" />
            <path fill="#ffb000" d="M0 0h18v3H0z" />
            <path fill="#fff" d="M3 5h2v1h1v1h1v2H6v1H5v1H3V9h2V7H3z" />
            <path className="cursor" fill="#fff" d="M9 9h5v2H9z" />
          </svg>
          <br />
          One memory.
        </h1>
        <p>
          A local desktop workspace for coding agents. <br />
          Keep project decisions when you switch agents.
        </p>
        <a className="explore" href="/product">
          Explore Kaio Code <ArrowRight size={18} />
        </a>
        <a
          className="scroll-down"
          href="#integrations"
          aria-label="Scroll to planned agent integrations"
        >
          <ArrowDown size={23} aria-hidden="true" />
        </a>
      </div>
      <section className="agents" id="integrations">
        <h2>Planned agent integrations</h2>
        {agentGroups.map((group) => (
          <div key={group.title}>
            <h3>{group.title}</h3>
            <ul>
              {group.agents.map(([icon, name]) => (
                <li key={name}>
                  {icon ? (
                    <img loading="lazy" src={'/' + icon + '.svg'} alt="" />
                  ) : (
                    <span aria-hidden="true">{name[0]}</span>
                  )}
                  {name}
                </li>
              ))}
            </ul>
          </div>
        ))}
      </section>
      <div className="cloud-band">
        <section className="split">
          <div>
            <small>Kaio Cloud / Planned</small>
            <h2>Close your laptop. Keep the task running.</h2>
            <p>
              Give an agent a dedicated cloud workspace. Come back to the same
              files, project decisions and Git diff, even from another device.
            </p>
            <a className="inline" href="/cloud">
              Explore Kaio Cloud <ArrowRight size={18} />
            </a>
          </div>
          <CloudPreview />
        </section>
      </div>
      <section className="split story">
        <div>
          <small>Project memory</small>
          <h2>Tell the next agent why.</h2>
          <p>
            A teammate asks why billing retries happen in the HTTP client. You
            worked that out with Claude Code last week. Now Codex can start with
            the decision and the code that explains it.
          </p>
          <a className="inline" href="/memory">
            Explore memory <ArrowRight size={18} />
          </a>
        </div>
        <div className="handoff">
          <Fox pose="peek" />
          <strong>
            <img src="/claude.svg" alt="" />
            Claude Code
          </strong>
          <p>
            Save the decision to retry requests in one place so billing never
            retries twice.
          </p>
          <div className="transfer">
            <ArrowDown size={17} /> Saved project decision
          </div>
          <strong>
            <img src="/codex.svg" alt="" />
            Codex
          </strong>
          <p>Check the current HTTP client before changing the billing code.</p>
        </div>
      </section>
    </>
  );
}

function CloudPreview() {
  const [paused, setPaused] = useState(false);
  const [tests, setTests] = useState(0);
  const complete = tests === 18;
  useEffect(() => {
    if (paused || complete) return;
    const timer = window.setInterval(
      () => setTests((count) => Math.min(18, count + 1)),
      1500,
    );
    return () => window.clearInterval(timer);
  }, [paused, complete]);
  return (
    <div className="cloud-preview">
      <div className="cloud-row">
        <b>billing-service</b>
        <code aria-live="polite">
          {complete ? 'Completed' : paused ? 'Paused' : 'Running'}
        </code>
      </div>
      <div className="cloud-task">
        <small>Workspace preview</small>
        <h3>Check the retry logic</h3>
        <p>
          {complete
            ? 'All tests passed. The changes are ready for review.'
            : paused
              ? 'Progress saved. Resume to continue the test run.'
              : 'Testing how the HTTP client handles duplicate requests.'}
        </p>
        <progress aria-label="Example test run" value={tests} max={18} />
      </div>
      <div className="cloud-row">
        <code>{tests} / 18 tests</code>
        <button onClick={() => (complete ? setTests(0) : setPaused(!paused))}>
          {paused || complete ? <Play size={15} /> : <Pause size={15} />}
          {complete ? 'Replay demo' : paused ? 'Resume demo' : 'Pause demo'}
        </button>
      </div>
    </div>
  );
}

function Cloud() {
  return (
    <>
      <section className="split">
        <div>
          <small>Example workflow</small>
          <h2>From a remote task to a reviewed diff.</h2>
        </div>
        <div className="cloud-steps">
          <article>
            <h3>01 / Choose what goes online</h3>
            <p>
              Start a cloud workspace for a selected repository and branch.
              Choose the agent and the project decisions it needs. Your other
              local projects and private threads stay on your computer.
            </p>
          </article>
          <article>
            <h3>02 / Leave the task running</h3>
            <p>
              Close your laptop while the agent runs the test suite. If a
              command needs permission, the agent waits for your approval. Check
              the request from the workspace dashboard.
            </p>
          </article>
          <article>
            <h3>03 / Inspect the result</h3>
            <p>
              Reconnect to review test output and the Git diff. Stop the
              workspace when you’re done and keep its files, settings and saved
              decisions for next time.
            </p>
          </article>
        </div>
      </section>
      <div className="cloud-band">
        <section className="split">
          <div>
            <small>Local or cloud</small>
            <h2>Where should your agent run?</h2>
          </div>
          <div className="prose">
            <p>
              Use the desktop app for work that depends on local tools or files.
              Choose Cloud for long tasks that need to continue while your
              machine is offline.
            </p>
            <p>
              Cloud is optional and still in planning. Pricing, supported agents
              and launch timing haven’t been announced.
            </p>
          </div>
        </section>
      </div>
    </>
  );
}

function Product() {
  return (
    <>
      <section className="columns">
        {[
          [
            'Choose a workspace',
            'Open a project, pick a Git worktree and select an installed agent. Your agent keeps its own sign-in, tools and model settings.',
          ],
          [
            'Guide the session',
            'Follow tool calls as they happen. Respond to approval requests in the originating thread or cancel the task.',
          ],
          [
            'Review the changes',
            'Inspect the Git diff, check any reported usage and save decisions that could help the next session.',
          ],
        ].map(([title, copy], i) => (
          <div key={title}>
            <small>0{i + 1}</small>
            <h3>{title}</h3>
            <p>{copy}</p>
          </div>
        ))}
      </section>
      <Walkthrough />
    </>
  );
}

function Memory() {
  return (
    <>
      <section id="memory" className="split">
        <div>
          <small>Four layers of memory</small>
          <h2>What stays private?</h2>
          <Fox pose="sleep" />
        </div>
        <div>
          {layers.map(([title, copy], i) => (
            <details key={title} open={i === 0}>
              <summary>
                {title}
                <Plus />
                <Minus />
              </summary>
              <p>{copy}</p>
            </details>
          ))}
        </div>
      </section>

      <div className="dark">
        <section className="split">
          <div>
            <small>Retrieval</small>
            <h2>What reaches the agent?</h2>
          </div>
          <div className="prose">
            <p>
              Kaio searches the current project for relevant decisions, paths
              and symbols. It skips ignored files, secrets, generated content
              and archives.
            </p>
            <p>
              Before including code, Kaio checks it against the current worktree
              and flags outdated references. Overlapping excerpts count only
              once toward the initial budget of 4,000 estimated tokens.
            </p>
            <p>
              Compatible agents can request evidence through scoped MCP tools.
              For others, you can review and attach it yourself. You can correct
              or delete saved decisions.
            </p>
          </div>
        </section>
      </div>
    </>
  );
}

function Architecture() {
  return (
    <>
      <section className="split flow">
        <div>
          <small>Session lifecycle</small>
          <h2>From a click to a running thread.</h2>
          <p>
            The desktop connects to a per-user daemon over an authenticated
            local API. Each agent runs in a separate process. Kaio tracks its
            own thread ID alongside the agent’s session ID.
          </p>
        </div>
        <div className="diagram">
          {[
            ['Tauri desktop', 'React + TypeScript'],
            ['Rust daemon', 'SQLite + FTS5'],
            ['Installed agent', 'Codex App Server or ACP'],
          ].map(([name, detail], i) => (
            <div key={name}>
              {i > 0 && <ArrowDown />}
              <article>
                <b>{name}</b>
                <code>{detail}</code>
              </article>
            </div>
          ))}
        </div>
      </section>
      <div className="dark">
        <section id="architecture">
          <small>System design</small>
          <h2>One desktop. Your own agents.</h2>
          <div className="columns">
            {architecture.map(([title, copy], i) => (
              <div key={title}>
                <small>0{i + 1}</small>
                <h3>{title}</h3>
                <p>{copy}</p>
              </div>
            ))}
          </div>
        </section>
      </div>

      <section className="split">
        <h2>When a window closes</h2>
        <div className="prose">
          <p>
            A session can keep running in the daemon. When the desktop
            reconnects, it requests events after the last one it received.
            Commands and approvals never run again just because the window
            reopened.
          </p>
          <p>
            If the daemon restarts, Kaio asks the agent to resume only when it
            supports that operation. Otherwise the thread appears as interrupted
            and its history stays available.
          </p>
        </div>
      </section>
    </>
  );
}

function Roadmap() {
  return (
    <>
      <section id="roadmap" className="split">
        <div>
          <small>Delivery plan</small>
          <h2>Five milestones</h2>
          <Fox pose="run" />
        </div>
        <div>
          {roadmap.map(([title, copy], i) => (
            <article key={title}>
              <span>0{i + 1}</span>
              <div>
                <h3>{title}</h3>
                <p>{copy}</p>
              </div>
            </article>
          ))}
        </div>
      </section>

      <div className="dark">
        <section className="split">
          <div>
            <small>Evaluation</small>
            <h2>How we’ll measure progress</h2>
          </div>
          <div className="prose">
            <p>
              We’ll compare the same ten tasks with memory on and off, running
              each three times with the same agent, model and repository
              revision.
            </p>
            <p>
              The goal is at least 30% fewer input tokens per successful
              returning task, lower billed cost and no drop in completed tasks.
              This is a target. Results will include retries, failures and the
              cost of saving memories.
            </p>
          </div>
        </section>
      </div>
    </>
  );
}

const pages = [
  { title: 'One workspace for your coding agents.', body: <Product /> },
  { title: 'You choose what carries over.', body: <Memory /> },
  { title: 'Your agents, online around the clock.', body: <Cloud /> },
  { title: 'How Kaio runs on your machine.', body: <Architecture /> },
  { title: 'Building Kaio Code for Windows.', body: <Roadmap /> },
];

export default function KaioCode() {
  const i = current ? links.indexOf(current) : -1;
  const page = pages[i];
  const next = links[i + 1];
  useEffect(() => {
    if (page) {
      document.title = current + ' — Kaio Code';
      document
        .querySelector('meta[name="description"]')
        ?.setAttribute('content', descriptions[i]);
      return;
    }
    function followOldLink() {
      if (links.some((link) => location.hash === '#' + link.toLowerCase())) {
        location.replace('/' + location.hash.slice(1));
      }
    }
    followOldLink();
    window.addEventListener('hashchange', followOldLink);
    return () => window.removeEventListener('hashchange', followOldLink);
  }, [page, i]);
  return (
    <div id="top">
      <Header />
      <main>
        {page ? (
          <>
            <div className="intro" data-page={current}>
              <section>
                <small>
                  {current === 'Cloud'
                    ? 'Kaio Cloud / Planned'
                    : current + ' / In development'}
                </small>
                <h1>{page.title}</h1>
                <p>{descriptions[i]}</p>
              </section>
            </div>
            {page.body}
            <a className="next" href={next ? '/' + next.toLowerCase() : '/'}>
              {next ? 'Next · ' + next : 'Back home'} <ArrowRight />
            </a>
          </>
        ) : (
          <Home />
        )}
      </main>
      <Footer />
    </div>
  );
}
