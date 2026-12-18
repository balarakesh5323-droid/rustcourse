# Design Spec: OpenCode SDK Assistant & Playground View

**Date:** 2026-12-18  
**Status:** Draft (Pending User Approval)  
**Target App:** `reference-app/` (RustVault)

---

## 1. Intent & Why

RustVault currently provides static, pre-authored documentation, syntax templates, error recipes, and lesson references. Learners reading or experimenting with Rust often encounter unfamiliar syntax (lifetimes, turbofish, trait bounds, macro expansions) or specific standard-library / crate methods that are not covered verbatim in the static vault.

Adding a dedicated **Assistant / Playground** view powered by `@opencode-ai/sdk` lets users paste any Rust code snippet, method signature, or question and get interactive, context-aware explanations directly inside RustVault—while keeping the rest of RustVault offline-first and self-contained.

---

## 2. Goals

1. **Dedicated Playground View (`/playground`):** Add a first-class page in `reference-app` reachable from the primary sidebar (`Sidebar.tsx`) and configurable in `SettingsPage`.
2. **Browser-Direct `@opencode-ai/sdk` Integration with Zero-CORS Dev Experience:** Use `@opencode-ai/sdk` browser client (`createOpencodeClient`) supporting both a Vite `/api/opencode` dev proxy (for `npm run dev` without CORS flags) and direct browser-to-server URLs (`http://localhost:4096` with `opencode serve --cors ...`).
3. **Structured Rust Learning Workflows:** Provide quick task presets (**Explain Syntax**, **Explain Method**, **Ownership & Lifetimes**, **Debug & Review**, **Freeform**) alongside a code snippet input and question composer so learners do not have to write repetitive prompt boilerplate.
4. **Rich Rendered Responses:** Stream or display OpenCode session responses through RustVault's existing `MarkdownRenderer` and `CodeBlock` components (Shiki syntax highlighting + copy support), with multi-turn follow-up support inside an OpenCode session.
5. **Discoverable Setup & Non-Blocking Behavior:** Clearly report connection state (`Checking`, `Connected`, `Disconnected`), list available providers/models from the OpenCode server, and show copyable `opencode serve` commands when no server is reachable.

---

## 3. Non-Goals & Anti-Goals

### Non-Goals
- Running a separate Node/Docker sidecar service that spawns `opencode` server-side (Option 3 was rejected).
- Adding inline "Explain with AI" buttons onto every existing `CodeBlock`, `TopicPage`, or `SyntaxPage` in this initial release.
- Replacing MiniSearch or offline `reference-content/` browsing.

### Anti-Goals
- **No Offline Regression:** RustVault must load and function normally when OpenCode is not running or is disabled in Settings.
- **No Node-Only SDK Leaks into Vite Bundle:** Browser code must import only the browser-safe client entrypoint from `@opencode-ai/sdk` (no `node:child_process`, `node:fs`, etc.), verified by `npm run build`.
- **No Hardcoded Model Lock-in:** Never hardcode a single provider/model ID; discover available models from the connected OpenCode server and allow user selection.
- **No Secret Persistence in `localStorage`:** Optional OpenCode server passwords (`OPENCODE_SERVER_PASSWORD`) must never be written to `localStorage` (keep in React state or `sessionStorage` only).
- **No Silent Prompt Hangs on Tool Permissions:** When OpenCode asks for tool/command permission, the UI must surface the request inline and let the user approve or deny rather than letting the prompt stall.

---

## 4. Constraints

- **Stack:** React 19, TypeScript (strict `tsc -b`), Tailwind CSS v4, Vite 6, React Router v7 inside `reference-app/`.
- **Workspace Integrity (ADR-04):** Root `Cargo.toml` and `lessons/` remain untouched.
- **CORS & Local Execution:** Because `@opencode-ai/sdk` runs in the browser, direct connections (`http://localhost:4096`) across ports require `opencode serve --cors <origin>`. During `npm run dev`, Vite's `/api/opencode` proxy bypasses cross-origin restrictions for `127.0.0.1:4096`.
- **Docker / Static Preview:** In `vite preview` or Docker (`nginx.conf`), there is no host Node process to spawn `opencode`, so the app connects directly from the user's browser to their local OpenCode URL (`http://localhost:4096` with `--cors`).

---

## 5. Approaches Considered

| Approach | Summary | Trade-offs | Decision |
|---|---|---|---|
| **1. Direct Browser SDK Only** | `@opencode-ai/sdk` client points straight at `http://localhost:4096` everywhere. | 100% static with zero Vite config, but always requires `opencode serve --cors ...` even during local `npm run dev`. | Not chosen |
| **2. Direct Browser SDK + Optional `/api/opencode` Vite Dev Proxy** | `@opencode-ai/sdk` browser client supports `'auto'` (uses `/api/opencode` in Vite dev, direct URL in preview/Docker), `'proxy'`, or `'direct'`. | Zero-CORS friction during `npm run dev` while keeping static builds and direct/custom server URLs fully supported. Minor proxy block in `vite.config.ts`. | **Selected** |
| **3. Node Sidecar Bridge** | Separate Node service using `createOpencode()` exposes custom REST/SSE APIs. | Extra runtime process/container to manage; duplicates SDK session/streaming behavior; contradicts browser-direct requirement. | Rejected |

---

## 6. Architecture & Component Design

### 6.1 Package & Dev Proxy
- Add `@opencode-ai/sdk` to `reference-app/package.json`.
- Update `reference-app/vite.config.ts` `server.proxy` with `/api/opencode` targeting `http://127.0.0.1:4096` (`changeOrigin: true`, rewriting `^/api/opencode` to `''`), mirroring the existing `/api/tts` proxy pattern.

### 6.2 Preferences & Storage (`types/content.ts`, `lib/storage.ts`, `pages/PkmPages.tsx`)
Extend `UserPreferences` with OpenCode settings (with backward-compatible defaults in `loadPkmState()`):
- `enableOpencode: boolean` (default `true`, matching `enableTts`)
- `opencodeConnectionMode: 'auto' | 'proxy' | 'direct'` (default `'auto'`, resolving to `/api/opencode` when `import.meta.env.DEV` is true and `opencodeBaseUrl` otherwise)
- `opencodeBaseUrl: string` (default `'http://localhost:4096'`)
- `opencodeModel: string` (default `''`, meaning server default unless the user picks one)

Expose these controls in `SettingsPage` (`PkmPages.tsx`) alongside existing Appearance / TTS toggles so users can hide the Playground nav item or configure their default server URL/mode.

### 6.3 OpenCode Browser Client Wrapper (`reference-app/src/lib/opencodeClient.ts`)
Encapsulates `@opencode-ai/sdk` browser client usage so UI components stay clean and testable:
- **Client Factory:** Instantiates `createOpencodeClient({ baseUrl, ... })` with optional HTTP Basic auth header (username `opencode` + user-entered password kept only in memory/`sessionStorage`) when configured.
- **Health & Discovery:** Checks server reachability and fetches available providers/models from the OpenCode server, returning structured status (`connected`, `unreachable`, `auth_required`, or error message).
- **Session Lifecycle & Rehydration:** Creates a new OpenCode session (`session.create`) using the server's default agent/tool configuration (**Full server defaults**, as decided by the user), supports fetching existing session messages (`session.messages`) to rehydrate after a page reload, and supports starting a fresh session at any time.
- **Prompt Formatting (`buildPlaygroundPrompt`):** Pure helper combining:
  1. Selected task preset instructions (focused on clear, accurate Rust explanations)
  2. Optional pasted Rust snippet / method signature in a fenced `rust` block
  3. User's follow-up question or extra context
- **Prompt Execution, Streaming & Tool Permissions:** Sends the prompt to the active session and subscribes to `event.subscribe` SSE events so partial assistant text, tool activity, and completion/error states update live in the UI. When the server emits a permission request event (`permission.asked` / permission prompt), surfaces it to the UI and resolves it via the SDK's permission reply API (`approve once`, `always allow`, or `reject`). Supports aborting/cancelling in-flight waits.

### 6.4 Session State Provider Above Routes (`reference-app/src/context/PlaygroundContext.tsx`) *(Architect Call)*
Lift the active OpenCode `sessionId`, message thread, streaming status, and pending permission requests into a React context mounted above `<Routes>` in `App.tsx` (alongside `VaultProvider`).
- **Why:** Navigating from `/playground` to `/topics/...` or `/settings` and back will not unmount or lose an active conversation or in-flight stream.
- **Reload Persistence:** Persist the active `sessionId` in `sessionStorage` (cleared when clicking **New Session** or closing the tab) and rehydrate messages from the OpenCode server on reload when reachable.

### 6.5 Dedicated Playground Page (`reference-app/src/pages/PlaygroundPage.tsx`)
Route: `/playground`, linked in `Sidebar.tsx` under **References & Tools** (hidden if `pkm.preferences.enableOpencode === false`).

Key UI sections:
1. **Top Connection & Session Bar:**
   - Status pill (`Connected` / `Checking...` / `Disconnected`) + Retry button
   - Connection settings toggle (Mode: Auto / Vite Proxy / Direct URL, Server URL input, optional Password input)
   - Model selector populated from connected OpenCode providers (plus "Server Default")
   - `New Session` button to clear the active thread and start a fresh OpenCode session
2. **Offline / Setup Guidance Banner (when disconnected):**
   - Clear instructions showing `opencode serve` (when using Vite dev proxy) and `opencode serve --cors http://localhost:4173` (or current `window.location.origin`) for direct browser access.
3. **Prompt & Snippet Composer:**
   - Mode selector chips:
     - **Explain Syntax** (line-by-line/token breakdown of Rust syntax constructs)
     - **Explain Method** (signature, receiver/self semantics, parameters, return type, traits, and usage example)
     - **Ownership & Lifetimes** (borrowing, moves, lifetimes, and why the borrow checker accepts/rejects it)
     - **Debug / Review** (spot bugs, compiler issues, or idiomatic improvements)
     - **Freeform** (open Rust Q&A)
   - Monospace Rust code/method input textarea (optional for Freeform, primary for Explain modes)
   - Instruction / follow-up question input (`Ctrl+Enter` / `Cmd+Enter` to submit)
4. **Conversation Thread & Inline Permission Prompts:**
   - User messages show the chosen mode badge, formatted snippet (`CodeBlock`), and question text.
   - Assistant responses render via `MarkdownRenderer` so Rust code examples automatically get Shiki highlighting and copy buttons.
   - Any pending tool/command permission request from OpenCode renders as an inline action card with **Allow Once**, **Always Allow**, and **Reject** buttons.
   - Assistant messages include an optional "Save to My Notes" action (reusing `VaultContext.upsertNote`) so learners can keep useful explanations in their personal vault.

---

## 7. Verification Plan

- **Type & Lint:** `npm run typecheck` and `npm run lint` pass with zero errors.
- **Production Bundle:** `npm run build` succeeds without bundling Node-only modules into client assets.
- **Automated Tests:** Extend `reference-app/scripts/test-vault.mjs` (or add a companion test script run by `npm test`) covering `buildPlaygroundPrompt`, connection URL resolution (`auto`/`proxy`/`direct`), and `loadPkmState()` preference defaults/migration.
- **Manual / Live Check:** Verify against a running `opencode serve` instance (or verify graceful disconnected UI when stopped).

---

## 8. Left to the Builder

- Verify the exact browser-safe subpath import and TypeScript response shapes of the installed `@opencode-ai/sdk` version (e.g., `@opencode-ai/sdk/client` vs `@opencode-ai/sdk/v2/client`) after `npm install`.
- Exact responsive layout split (two-column composer + thread on wide screens vs stacked) consistent with existing RustVault pages.
- Exact wording of the system/preset prompt templates in `buildPlaygroundPrompt`.
- Choice of icon in `Sidebar.tsx` (e.g., `Sparkles` or `Bot` from `lucide-react`).
