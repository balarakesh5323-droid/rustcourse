# OpenCode SDK Assistant & Playground Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a dedicated `/playground` AI Assistant view to RustVault (`reference-app/`) powered by `@opencode-ai/sdk` so learners can send Rust snippets, methods, or questions to a local OpenCode server and view Shiki-highlighted explanations with live streaming and tool-permission controls.

**Architecture:** Browser-direct `@opencode-ai/sdk` client (`createOpencodeClient`) backed by an optional Vite `/api/opencode` dev proxy (`auto` mode uses `/api/opencode` during `npm run dev` to avoid CORS friction and `http://localhost:4096` in static/preview/Docker builds). Active session ID, streaming state, conversation thread, and inline permission requests live in a `PlaygroundContext` mounted above `<Routes>` so in-app navigation and tab refreshes preserve the session.

**Tech Stack:** React 19, TypeScript (strict), Tailwind CSS v4, Vite 6, React Router v7, `@opencode-ai/sdk`, Node 26 native test runner (`node --test`).

**Spec:** `docs/superpowers/specs/2026-12-18-opencode-playground-design.md`

## Global Constraints

- Stack: React 19, TypeScript (`strict: true`, `noUnusedLocals: true`, `noUnusedParameters: true`, `noUncheckedIndexedAccess: true`), Tailwind CSS v4, Vite 6, React Router v7 inside `reference-app/`.
- Workspace Integrity (ADR-04): Root `Cargo.toml` and `lessons/` remain untouched.
- No Offline Regression: RustVault must load and function normally when OpenCode is not running or is disabled in Settings.
- No Node-Only SDK Leaks into Vite Bundle: Browser code must import only the browser-safe client entrypoint from `@opencode-ai/sdk` (no `node:child_process`, `node:fs`, etc.), verified by `npm run build`.
- No Hardcoded Model Lock-in: Never hardcode a single provider/model ID; discover available models from the connected OpenCode server and allow user selection.
- No Secret Persistence in `localStorage`: Optional OpenCode server passwords (`OPENCODE_SERVER_PASSWORD`) must never be written to `localStorage` (keep in React state or `sessionStorage` only).
- No Silent Prompt Hangs on Tool Permissions: When OpenCode asks for tool/command permission, the UI must surface the request inline and let the user approve or deny rather than letting the prompt stall.

## Review Focus

- Empty or whitespace-only code snippet paired with an empty or whitespace-only question submitted in Playground -> blocked before session creation or `session.prompt` (pinned in Task 3).
- Trailing-slash, whitespace-padded, or malformed `opencodeBaseUrl` in preferences -> normalized cleanly (trimmed, trailing `/` stripped) and invalid URLs caught safely without crashing (pinned in Task 2).
- Legacy `localStorage` (`rustvault.pkm.v1`) payload missing new `enableOpencode` / `opencodeConnectionMode` / `opencodeBaseUrl` / `opencodeModel` fields -> `loadPkmState()` hydrates safe defaults while preserving existing bookmarks, notes, and theme (pinned in Task 2).
- SSE stream emits `permission.asked` while a prompt is in flight -> pending permission prompt is queued in state immediately and removed on `permission.replied` rather than hanging (pinned in Task 3).
- User clicks `Cancel` or `New Session` while an assistant response is streaming -> stale SSE events from the previous `sessionId` are ignored and do not leak into the new thread (pinned in Task 3).

---

## File Structure

- Modify: `reference-app/package.json` — add `@opencode-ai/sdk` dependency and run `scripts/test-opencode.mjs` in `npm test`.
- Modify: `reference-app/vite.config.ts` — add `/api/opencode` dev proxy to `http://127.0.0.1:4096`.
- Modify: `reference-app/src/types/content.ts` — add `OpencodeConnectionMode`, extend `UserPreferences`.
- Create: `reference-app/src/lib/opencodeConfig.ts` — URL resolution (`auto`/`proxy`/`direct`), Basic Auth header builder, `sessionStorage` helpers for `sessionId` and optional password.
- Modify: `reference-app/src/lib/storage.ts` — default values and safe migration for OpenCode preferences in `loadPkmState()`.
- Create: `reference-app/src/lib/opencodePrompts.ts` — `PlaygroundMode` definitions, `canSubmitPlaygroundInput`, `buildPlaygroundPrompt`.
- Create: `reference-app/src/lib/opencodeClient.ts` — browser-safe `@opencode-ai/sdk` wrapper + pure `reduceStreamEvent` state reducer.
- Create: `reference-app/src/context/PlaygroundContext.tsx` — session/stream/permission state provider mounted above `<Routes>`.
- Create: `reference-app/src/pages/PlaygroundPage.tsx` — dedicated `/playground` UI with connection bar, setup card, preset composer, conversation thread, inline permission cards, and "Save to My Notes".
- Modify: `reference-app/src/pages/PkmPages.tsx` — add OpenCode Playground settings controls to `SettingsPage`.
- Modify: `reference-app/src/components/layout/Sidebar.tsx` — add `/playground` navigation link under References & Tools (hidden when `enableOpencode === false`).
- Modify: `reference-app/src/App.tsx` — wrap `<Routes>` with `PlaygroundProvider` and register `/playground`.
- Create: `reference-app/scripts/test-opencode.mjs` — Node unit tests for config resolution, storage migration, prompt building, and stream/permission reducer.

---

### Task 1: Install `@opencode-ai/sdk` and Configure Vite Dev Proxy

**Files:**
- Modify: `reference-app/package.json`
- Modify: `reference-app/vite.config.ts`

**Interfaces:**
- Produces: `@opencode-ai/sdk` installed in `reference-app/node_modules`; `/api/opencode` proxy in Vite dev server forwarding to `http://127.0.0.1:4096`.

- [ ] **Step 1: Install `@opencode-ai/sdk` in `reference-app/`**

Run in `reference-app/`:
`npm install @opencode-ai/sdk`

- [ ] **Step 2: Inspect installed `@opencode-ai/sdk` browser client exports**

Check `reference-app/node_modules/@opencode-ai/sdk/package.json` exports and verify the exact browser-safe client subpath (`@opencode-ai/sdk/client` vs `@opencode-ai/sdk/v2/client`) and its exported `createOpencodeClient`, `session`, `provider`, `event`, and `permission` method signatures. Record the exact import path in `src/lib/opencodeClient.ts` when implementing Task 3.

- [ ] **Step 3: Add `/api/opencode` proxy to `reference-app/vite.config.ts`**

Add a proxy entry under `server.proxy` alongside `/api/tts`:
```ts
'/api/opencode': {
  target: 'http://127.0.0.1:4096',
  changeOrigin: true,
  rewrite: (reqPath) => reqPath.replace(/^\/api\/opencode/, ''),
},
```

- [ ] **Step 4: Verify baseline build and typecheck**

Run in `reference-app/`:
`npm run typecheck; npm run build`
Expected: Exit code 0 with zero TypeScript or Vite bundling errors.

- [ ] **Step 5: Commit**

```bash
git add reference-app/package.json reference-app/package-lock.json reference-app/vite.config.ts
git commit -m "chore: install @opencode-ai/sdk and add /api/opencode dev proxy"
```

---

### Task 2: OpenCode Preferences, Storage Migration, Config Helpers, and Settings UI

**Files:**
- Modify: `reference-app/src/types/content.ts:240-245`
- Create: `reference-app/src/lib/opencodeConfig.ts`
- Modify: `reference-app/src/lib/storage.ts:1-63`
- Modify: `reference-app/src/pages/PkmPages.tsx:480-607`
- Test: `reference-app/scripts/test-opencode.mjs`

**Interfaces:**
- Consumes: `UserPreferences`, `PkmState` in `src/types/content.ts`.
- Produces:
  - `OpencodeConnectionMode = 'auto' | 'proxy' | 'direct'`
  - `UserPreferences` fields: `enableOpencode: boolean`, `opencodeConnectionMode: OpencodeConnectionMode`, `opencodeBaseUrl: string`, `opencodeModel: string`
  - `DEFAULT_OPENCODE_BASE_URL = 'http://localhost:4096'`
  - `resolveOpencodeBaseUrl(mode: OpencodeConnectionMode, directUrl: string, isDev?: boolean): { ok: true; baseUrl: string } | { ok: false; error: string }`
  - `buildBasicAuthHeader(password: string): string | undefined`
  - `loadStoredSessionId(): string | null`, `saveStoredSessionId(id: string | null): void`
  - `loadStoredServerPassword(): string`, `saveStoredServerPassword(password: string): void`

- [ ] **Step 1: Write failing unit tests in `reference-app/scripts/test-opencode.mjs`**

Create `reference-app/scripts/test-opencode.mjs` using `node:test` and `node:assert/strict`:
- `test('resolveOpencodeBaseUrl resolves auto, proxy, and normalizes trailing slashes')`:
  - `resolveOpencodeBaseUrl('auto', 'http://localhost:4096', true)` -> `{ ok: true, baseUrl: '/api/opencode' }`
  - `resolveOpencodeBaseUrl('auto', '  http://localhost:4096/// ', false)` -> `{ ok: true, baseUrl: 'http://localhost:4096' }`
  - `resolveOpencodeBaseUrl('proxy', 'http://localhost:4096', false)` -> `{ ok: true, baseUrl: '/api/opencode' }`
  - `resolveOpencodeBaseUrl('direct', 'http://127.0.0.1:4096/', true)` -> `{ ok: true, baseUrl: 'http://127.0.0.1:4096' }`
  - `resolveOpencodeBaseUrl('direct', 'not-a-url', true)` -> `{ ok: false, error: ... }`
  - `resolveOpencodeBaseUrl('direct', '   ', true)` -> `{ ok: false, error: ... }`
- `test('buildBasicAuthHeader encodes opencode:<password> only when non-empty')`:
  - `buildBasicAuthHeader('')` -> `undefined`
  - `buildBasicAuthHeader('secret')` -> `'Basic ' + btoa('opencode:secret')`
- `test('loadPkmState migrates legacy storage missing OpenCode fields')`:
  - Mock `globalThis.localStorage` with `{ bookmarks: ['ownership'], preferences: { theme: 'light' } }`, call `loadPkmState()`, assert `bookmarks` is `['ownership']`, `preferences.theme` is `'light'`, `preferences.enableOpencode` is `true`, `preferences.opencodeConnectionMode` is `'auto'`, `preferences.opencodeBaseUrl` is `'http://localhost:4096'`, `preferences.opencodeModel` is `''`.

- [ ] **Step 2: Run test to verify it fails**

Run in `reference-app/`:
`node --test scripts/test-opencode.mjs`
Expected: FAIL (`ERR_MODULE_NOT_FOUND` for `opencodeConfig.ts` / missing fields).

- [ ] **Step 3: Update `UserPreferences` in `reference-app/src/types/content.ts`**

Add `export type OpencodeConnectionMode = 'auto' | 'proxy' | 'direct';` and add `enableOpencode`, `opencodeConnectionMode`, `opencodeBaseUrl`, and `opencodeModel` to `UserPreferences`.

- [ ] **Step 4: Implement `reference-app/src/lib/opencodeConfig.ts`**

Implement `DEFAULT_OPENCODE_BASE_URL`, `resolveOpencodeBaseUrl`, `buildBasicAuthHeader`, `loadStoredSessionId`, `saveStoredSessionId`, `loadStoredServerPassword`, and `saveStoredServerPassword`. Keep zero `@/` path aliases inside `opencodeConfig.ts` (and guard `import.meta.env?.DEV` + `typeof sessionStorage !== 'undefined'`) so Node can execute it directly.

- [ ] **Step 5: Update `reference-app/src/lib/storage.ts`**

Use relative import `../types/content.ts` (or `.js` compatible with TS `allowImportingTsExtensions` — verify `tsc -b` allows it; otherwise keep `@/types/content` only if needed, wait: `storage.ts` currently imports `from '@/types/content'` which `Node` won't resolve unless `storage.ts` uses `import type`! Since `import type` is erased by Node's `--experimental-strip-types`, `import type` works in Node even with `@/`!). Add defaults for `enableOpencode: true`, `opencodeConnectionMode: 'auto'`, `opencodeBaseUrl: 'http://localhost:4096'`, and `opencodeModel: ''` in `DEFAULT_PKM_STATE` and `loadPkmState()`.

- [ ] **Step 6: Add OpenCode Settings controls to `SettingsPage` in `reference-app/src/pages/PkmPages.tsx`**

Add a section in `SettingsPage` allowing users to:
- Toggle **OpenCode AI Playground** (`Enabled` / `Hidden`) via `updatePreferences({ enableOpencode })`
- Select **Default Connection Mode** (`Auto`, `Vite Proxy (/api/opencode)`, `Direct URL`)
- Edit **Direct Server URL** (`opencodeBaseUrl`)

- [ ] **Step 7: Run tests and typecheck to verify Task 2 passes**

Run in `reference-app/`:
`node --test scripts/test-opencode.mjs; npm run typecheck`
Expected: All Task 2 tests PASS, `tsc -b --noEmit` exits 0.

- [ ] **Step 8: Commit**

```bash
git add reference-app/src/types/content.ts reference-app/src/lib/opencodeConfig.ts reference-app/src/lib/storage.ts reference-app/src/pages/PkmPages.tsx reference-app/scripts/test-opencode.mjs
git commit -m "feat: add OpenCode preferences, config resolution, and settings UI"
```

---

### Task 3: Prompt Presets & OpenCode Browser Client Wrapper

**Files:**
- Create: `reference-app/src/lib/opencodePrompts.ts`
- Create: `reference-app/src/lib/opencodeClient.ts`
- Test: `reference-app/scripts/test-opencode.mjs`

**Interfaces:**
- Consumes: `buildBasicAuthHeader` from `./opencodeConfig`, installed `@opencode-ai/sdk` browser client entrypoint.
- Produces:
  - `PlaygroundMode = 'explain-syntax' | 'explain-method' | 'ownership-lifetimes' | 'debug-review' | 'freeform'`
  - `PLAYGROUND_PRESETS: ReadonlyArray<{ id: PlaygroundMode; label: string; description: string; codePlaceholder: string; questionPlaceholder: string }>`
  - `canSubmitPlaygroundInput(mode: PlaygroundMode, code: string, question: string): boolean`
  - `buildPlaygroundPrompt(input: { mode: PlaygroundMode; code: string; question: string }): string`
  - `PlaygroundMessage`, `PendingPermission`, `OpencodeModelOption`, `OpencodeHealthResult`, `StreamEventState`
  - `reduceStreamEvent(state: StreamEventState, event: unknown, activeSessionId: string): StreamEventState`
  - `OpencodeBrowserService` functions: `checkOpencodeHealth`, `fetchOpencodeModels`, `createOpencodeSession`, `fetchSessionMessages`, `sendSessionPrompt`, `subscribeSessionEvents`, `replyToPermission`

- [ ] **Step 1: Add failing tests to `reference-app/scripts/test-opencode.mjs`**

Add tests for `opencodePrompts.ts` and `reduceStreamEvent`:
- `test('canSubmitPlaygroundInput rejects blank code + blank question')`:
  - `canSubmitPlaygroundInput('explain-syntax', '   \n ', '  ')` -> `false`
  - `canSubmitPlaygroundInput('explain-syntax', 'fn main() {}', '')` -> `true`
  - `canSubmitPlaygroundInput('freeform', '', 'What is Deref?')` -> `true`
- `test('buildPlaygroundPrompt formats preset instructions, fenced rust block, and question')`:
  - Call `buildPlaygroundPrompt({ mode: 'explain-method', code: 'v.iter().map(|x| x + 1)', question: 'Why does this need collect?' })` and assert output contains mode-specific instruction, ```` ```rust ```` block with `v.iter().map(|x| x + 1)`, and the user's question.
- `test('reduceStreamEvent queues permission.asked, clears on permission.replied, and ignores stale session events')`:
  - Verify `permission.asked` for `activeSessionId` adds an item to `pendingPermissions`.
  - Verify `permission.replied` removes that request ID from `pendingPermissions`.
  - Verify events with a different `sessionID` do not mutate `streamingText` or `pendingPermissions`.
  - Verify text part updates for `activeSessionId` update `streamingText` and `session.idle` / completion marks `isStreaming: false`.

- [ ] **Step 2: Run test to verify it fails**

Run in `reference-app/`:
`node --test scripts/test-opencode.mjs`
Expected: FAIL (missing `opencodePrompts.ts` / `reduceStreamEvent`).

- [ ] **Step 3: Implement `reference-app/src/lib/opencodePrompts.ts`**

Define `PlaygroundMode`, `PLAYGROUND_PRESETS`, `canSubmitPlaygroundInput`, and `buildPlaygroundPrompt`. Each preset includes focused Rust-learning instructions (syntax token breakdown, method signature + receiver/return types + trait bounds, ownership/borrowing/lifetimes, compiler/idiom review, or general Rust Q&A).

- [ ] **Step 4: Implement `reference-app/src/lib/opencodeClient.ts`**

Import `createOpencodeClient` from the browser-safe `@opencode-ai/sdk` client subpath verified in Task 1. Implement:
- `createConfiguredClient({ baseUrl, password })` passing a custom `fetch` wrapper when `password` is set so `Authorization` header is attached cleanly.
- `checkOpencodeHealth`, `fetchOpencodeModels` (normalizing `provider.list` output into sorted `{ id, providerId, modelId, label }[]`), `createOpencodeSession` (using full server defaults — do not override/disable tools), `fetchSessionMessages` (mapping server message parts into `PlaygroundMessage[]`), `sendSessionPrompt` (accepting optional `model` `{ providerID, modelID }` and `AbortSignal`), `subscribeSessionEvents` (streaming via `event.subscribe` with abort handling), and `replyToPermission(config, requestId, reply: 'once' | 'always' | 'reject')`.
- Pure `reduceStreamEvent(state, event, activeSessionId)` handling text part deltas/updates, `session.idle` / `session.error`, and `permission.asked` / `permission.replied` while ignoring events whose `sessionID` does not match `activeSessionId`.

- [ ] **Step 5: Run tests and typecheck to verify Task 3 passes**

Run in `reference-app/`:
`node --test scripts/test-opencode.mjs; npm run typecheck`
Expected: All tests PASS and `tsc -b --noEmit` exits 0.

- [ ] **Step 6: Commit**

```bash
git add reference-app/src/lib/opencodePrompts.ts reference-app/src/lib/opencodeClient.ts reference-app/scripts/test-opencode.mjs
git commit -m "feat: add OpenCode prompt presets and browser SDK client wrapper"
```

---

### Task 4: `PlaygroundContext`, Routing, and Sidebar Navigation

**Files:**
- Create: `reference-app/src/context/PlaygroundContext.tsx`
- Modify: `reference-app/src/App.tsx`
- Modify: `reference-app/src/components/layout/Sidebar.tsx`

**Interfaces:**
- Consumes: `useVault` (`VaultContext`), `opencodeConfig.ts`, `opencodePrompts.ts`, `opencodeClient.ts`.
- Produces:
  - `PlaygroundProvider`, `usePlayground()` exposing:
    - `connectionStatus: 'checking' | 'connected' | 'unreachable' | 'auth_required' | 'error'`
    - `connectionError: string | null`, `resolvedBaseUrl: string`
    - `password: string`, `setPassword: (pw: string) => void`
    - `models: OpencodeModelOption[]`, `selectedModel: string`, `setSelectedModel: (id: string) => void`
    - `sessionId: string | null`, `messages: PlaygroundMessage[]`, `isStreaming: boolean`, `streamingText: string`, `pendingPermissions: PendingPermission[]`
    - `checkConnection: () => Promise<void>`, `sendPrompt: (input: { mode: PlaygroundMode; code: string; question: string }) => Promise<void>`, `cancelActivePrompt: () => void`, `newSession: () => void`, `answerPermission: (requestId: string, reply: 'once' | 'always' | 'reject') => Promise<void>`

- [ ] **Step 1: Implement `reference-app/src/context/PlaygroundContext.tsx`**

Mount SSE subscription and in-flight prompt state inside `PlaygroundProvider`:
- On mount (when `pkm.preferences.enableOpencode` is true) and when connection preferences change, check OpenCode health & load models; if `loadStoredSessionId()` returns an ID, rehydrate messages via `fetchSessionMessages` (falling back to clearing the stale ID if the session no longer exists on the server).
- Manage `AbortController` for active `sendPrompt` / SSE stream so `cancelActivePrompt()` or `newSession()` aborts any in-flight stream and clears `pendingPermissions` without leaking stale chunks.
- Ensure `answerPermission` calls `replyToPermission` and updates `pendingPermissions` even if the SSE `permission.replied` event arrives slightly earlier or later.

- [ ] **Step 2: Wire `PlaygroundProvider` and `/playground` route in `reference-app/src/App.tsx`**

Wrap `<BrowserRouter>` / `<AppShell>` children in `<PlaygroundProvider>` inside `<VaultProvider>`, and add `<Route path="/playground" element={<PlaygroundPage />} />` (using a placeholder or Task 5's `PlaygroundPage`).

- [ ] **Step 3: Add AI Playground link to `reference-app/src/components/layout/Sidebar.tsx`**

In the **References & Tools** section of `Sidebar.tsx`, render a `<NavLink to="/playground">` item (using `Sparkles` from `lucide-react`) whenever `pkm.preferences.enableOpencode` is true.

- [ ] **Step 4: Verify typecheck**

Run in `reference-app/`:
`npm run typecheck`
Expected: If `PlaygroundPage` is created in Task 5, either stub `PlaygroundPage.tsx` now or combine verification after Task 5's page creation. Better: create a minimal compiling `PlaygroundPage.tsx` shell in Step 2 or complete Task 5 before final typecheck — wait: each task should compile independently! So create a minimal `PlaygroundPage` stub in `src/pages/PlaygroundPage.tsx` if needed for Step 4, or keep Task 4 and Task 5 cleanly ordered by creating the `PlaygroundPage` shell in Task 4 and fleshing out UI + tests in Task 5. Let's create `PlaygroundPage` shell here so Task 4 compiles & passes `npm run typecheck` cleanly!

- [ ] **Step 5: Commit**

```bash
git add reference-app/src/context/PlaygroundContext.tsx reference-app/src/App.tsx reference-app/src/components/layout/Sidebar.tsx reference-app/src/pages/PlaygroundPage.tsx
git commit -m "feat: add PlaygroundContext above routes and wire /playground navigation"
```

---

### Task 5: Dedicated `PlaygroundPage` UI, Note Saving, and Full Verification

**Files:**
- Modify: `reference-app/src/pages/PlaygroundPage.tsx`
- Modify: `reference-app/package.json`

**Interfaces:**
- Consumes: `usePlayground()` (`PlaygroundContext`), `useVault()` (`upsertNote` for Save to My Notes), `PLAYGROUND_PRESETS` & `canSubmitPlaygroundInput` (`opencodePrompts.ts`), `CodeBlock` (`components/code/CodeBlock.tsx`), `MarkdownRenderer` (`components/markdown/MarkdownRenderer.tsx`).

- [ ] **Step 1: Build the full `PlaygroundPage` UI in `reference-app/src/pages/PlaygroundPage.tsx`**

Implement the Playground interface styled consistently with RustVault (`dark:bg-[#0f1523]`, `border-slate-200 dark:border-slate-800`, orange-500 accents):
1. **Header & Connection Bar:**
   - Status badge (`Connected`, `Checking`, `Auth Required`, `Disconnected`), Retry button, active `sessionId` indicator, **New Session** button, and **Stop** button when `isStreaming`.
   - Collapsible connection drawer: Mode (`Auto`, `Vite Proxy`, `Direct URL`), Server URL input, optional Password input (stored in `sessionStorage` only, masked input with clear label), and Model dropdown (`models` + "Server Default").
2. **Disconnected / Auth Setup Banner:**
   - Shown when `connectionStatus !== 'connected'` (non-blocking), displaying copyable commands:
     - Vite dev (`import.meta.env.DEV`): `opencode serve`
     - Direct browser access: `opencode serve --cors ${window.location.origin}`
3. **Preset Mode Chips & Composer:**
   - Five mode chips (`Explain Syntax`, `Explain Method`, `Ownership & Lifetimes`, `Debug / Review`, `Freeform`).
   - Monospace Rust code/method `<textarea>` + question `<textarea>` with `Ctrl+Enter` / `Cmd+Enter` submit handler guarded by `canSubmitPlaygroundInput`.
4. **Conversation Thread, Inline Permission Cards & Save to Notes:**
   - Render user turns with mode badge, optional `CodeBlock` (`language="rust"`), and question text.
   - Render assistant turns and active `streamingText` via `MarkdownRenderer` (Shiki highlighting + copy buttons), plus error callouts if a turn fails.
   - Render each item in `pendingPermissions` as an inline card showing tool/command details and **Allow Once**, **Always Allow**, and **Reject** buttons calling `answerPermission`.
   - Add a **Save to My Notes** button on completed assistant messages that calls `upsertNote` (`targetType: 'general'`, `tags: ['playground', mode]`) with a confirmation state (`Saved`).

- [ ] **Step 2: Wire `scripts/test-opencode.mjs` into `npm test` in `reference-app/package.json`**

Update `"test"` script in `reference-app/package.json`:
`"test": "node scripts/test-vault.mjs && node --test scripts/test-opencode.mjs"`
(Note: inside npm scripts on Windows/cross-platform, `&&` runs under `cmd.exe` by default for npm scripts, or `node scripts/test-vault.mjs && node --test scripts/test-opencode.mjs` works in npm! Verify by running `npm test`.)

- [ ] **Step 3: Run full verification suite**

Run in `reference-app/`:
`npm run typecheck; npm run lint; npm test; npm run build`
Expected:
- `tsc -b --noEmit`: 0 errors
- `eslint .`: 0 errors
- `npm test`: `test-vault.mjs` AND all `test-opencode.mjs` tests PASS
- `npm run build`: succeeds cleanly with zero Node-only SDK bundle errors

- [ ] **Step 4: Commit**

```bash
git add reference-app/src/pages/PlaygroundPage.tsx reference-app/package.json
git commit -m "feat: implement PlaygroundPage UI and integrate OpenCode tests"
```
