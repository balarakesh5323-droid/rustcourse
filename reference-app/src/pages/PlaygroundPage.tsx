import React, { useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import {
  AlertCircle,
  BookmarkPlus,
  Check,
  ChevronDown,
  ChevronRight,
  Copy,
  HelpCircle,
  History,
  KeyRound,
  Loader2,
  PlugZap,
  RefreshCw,
  RotateCcw,
  Send,
  Settings2,
  ShieldAlert,
  Sparkles,
  Square,
  Trash2,
  Wrench,
} from 'lucide-react';
import { CodeBlock } from '@/components/code/CodeBlock';
import { MarkdownRenderer } from '@/components/markdown/MarkdownRenderer';
import { Badge } from '@/components/ui/Badge';
import { usePlayground } from '@/context/PlaygroundContext';
import { useVault } from '@/context/VaultContext';
import { copyToClipboard } from '@/lib/clipboard';
import { formatPermissionMetadata, type PendingQuestion } from '@/lib/opencodeClient';
import {
  canSubmitPlaygroundInput,
  getPlaygroundPreset,
  PLAYGROUND_PRESETS,
  type PlaygroundMode,
} from '@/lib/opencodePrompts';
import type { OpencodeConnectionMode } from '@/types/content';

const STARTER_EXAMPLES: ReadonlyArray<{
  label: string;
  mode: PlaygroundMode;
  code: string;
  question: string;
}> = [
  {
    label: 'Lifetime syntax',
    mode: 'explain-syntax',
    code: "fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {\n    if x.len() > y.len() { x } else { y }\n}",
    question: "What does 'a mean on both the parameters and return type?",
  },
  {
    label: 'Iterator method',
    mode: 'explain-method',
    code: 'pub fn filter_map<B, F>(self, f: F) -> FilterMap<Self, F>\nwhere\n    Self: Sized,\n    F: FnMut(Self::Item) -> Option<B>',
    question: 'Explain the trait bounds and when to use filter_map instead of filter().map().',
  },
  {
    label: 'Borrow conflict',
    mode: 'ownership-lifetimes',
    code: 'let mut scores = vec![10, 20, 30];\nlet first = &scores[0];\nscores.push(40);\nprintln!("{first}");',
    question: 'Why does the borrow checker reject scores.push(40) here?',
  },
];

function StatusPill({
  status,
  version,
}: {
  status: ReturnType<typeof usePlayground>['connectionStatus'];
  version: string | null;
}) {
  if (status === 'connected') {
    return (
      <span className="inline-flex items-center gap-1.5 rounded-full border border-emerald-500/30 bg-emerald-500/10 px-2.5 py-1 text-xs font-medium text-emerald-700 dark:text-emerald-300">
        <span className="h-2 w-2 rounded-full bg-emerald-500" />
        Connected{version ? ` (v${version})` : ''}
      </span>
    );
  }
  if (status === 'checking') {
    return (
      <span className="inline-flex items-center gap-1.5 rounded-full border border-amber-500/30 bg-amber-500/10 px-2.5 py-1 text-xs font-medium text-amber-700 dark:text-amber-300">
        <Loader2 className="h-3 w-3 animate-spin" />
        Checking server...
      </span>
    );
  }
  if (status === 'auth_required') {
    return (
      <span className="inline-flex items-center gap-1.5 rounded-full border border-amber-500/30 bg-amber-500/10 px-2.5 py-1 text-xs font-medium text-amber-700 dark:text-amber-300">
        <KeyRound className="h-3 w-3" />
        Password Required
      </span>
    );
  }
  return (
    <span className="inline-flex items-center gap-1.5 rounded-full border border-rose-500/30 bg-rose-500/10 px-2.5 py-1 text-xs font-medium text-rose-700 dark:text-rose-300">
      <span className="h-2 w-2 rounded-full bg-rose-500" />
      Disconnected
    </span>
  );
}

function QuestionPromptCard({
  pending,
  onSubmit,
  onDismiss,
}: {
  pending: PendingQuestion;
  onSubmit: (requestId: string, answers: Array<Array<string>>) => Promise<void>;
  onDismiss: (requestId: string) => Promise<void>;
}) {
  const [selectedByIdx, setSelectedByIdx] = useState<Record<number, string[]>>({});
  const [customByIdx, setCustomByIdx] = useState<Record<number, string>>({});
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const toggleChoice = (qIdx: number, label: string, multiple?: boolean) => {
    setSelectedByIdx((prev) => {
      const current = prev[qIdx] ?? [];
      if (multiple) {
        return {
          ...prev,
          [qIdx]: current.includes(label) ? current.filter((x) => x !== label) : [...current, label],
        };
      }
      return {
        ...prev,
        [qIdx]: current.includes(label) ? [] : [label],
      };
    });
  };

  const handleAnswer = async (e: React.FormEvent) => {
    e.preventDefault();
    const answers = pending.questions.map((_, idx) => {
      const selected = selectedByIdx[idx] ?? [];
      const custom = (customByIdx[idx] ?? '').trim();
      return custom ? [...selected, custom] : selected;
    });
    if (answers.some((arr) => arr.length === 0)) {
      setError('Please select or type an answer for each question.');
      return;
    }

    setBusy(true);
    setError(null);
    try {
      await onSubmit(pending.id, answers);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to submit answer.');
    } finally {
      setBusy(false);
    }
  };

  const handleReject = async () => {
    setBusy(true);
    setError(null);
    try {
      await onDismiss(pending.id);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to dismiss question.');
    } finally {
      setBusy(false);
    }
  };

  return (
    <form
      onSubmit={(e) => void handleAnswer(e)}
      className="space-y-3 rounded-xl border border-sky-500/40 bg-sky-500/10 p-4 text-xs"
    >
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2 font-semibold text-sky-800 dark:text-sky-200">
          <HelpCircle className="h-4 w-4" />
          OpenCode is asking for clarification
        </div>
        <button
          type="button"
          disabled={busy}
          onClick={() => void handleReject()}
          className="rounded-lg border border-slate-300 px-2.5 py-1 font-medium text-slate-600 hover:border-rose-400 hover:text-rose-600 disabled:opacity-50 dark:border-slate-700 dark:text-slate-300"
        >
          Dismiss
        </button>
      </div>

      <div className="space-y-3">
        {pending.questions.map((q, qIdx) => {
          const selected = selectedByIdx[qIdx] ?? [];
          return (
            <div
              key={`${pending.id}-q-${qIdx}`}
              className="space-y-2 rounded-lg border border-sky-500/20 bg-white/80 p-3 dark:bg-slate-900/70"
            >
              <div className="font-semibold text-slate-800 dark:text-slate-100">
                {q.header ? <span className="mr-2 text-sky-600 dark:text-sky-300">[{q.header}]</span> : null}
                {q.question}
              </div>

              {q.options.length > 0 ? (
                <div className="grid gap-1.5 sm:grid-cols-2">
                  {q.options.map((opt) => {
                    const active = selected.includes(opt.label);
                    return (
                      <button
                        key={opt.label}
                        type="button"
                        onClick={() => toggleChoice(qIdx, opt.label, q.multiple)}
                        className={`rounded-lg border p-2 text-left transition ${
                          active
                            ? 'border-sky-500 bg-sky-500/15 text-sky-900 dark:text-sky-100'
                            : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-sky-500/40 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-300'
                        }`}
                      >
                        <div className="font-medium">{opt.label}</div>
                        {opt.description ? (
                          <div className="mt-0.5 text-[11px] text-slate-500 dark:text-slate-400">
                            {opt.description}
                          </div>
                        ) : null}
                      </button>
                    );
                  })}
                </div>
              ) : null}

              {q.custom !== false ? (
                <input
                  type="text"
                  value={customByIdx[qIdx] ?? ''}
                  onChange={(e) => setCustomByIdx((prev) => ({ ...prev, [qIdx]: e.target.value }))}
                  placeholder="Optional custom answer..."
                  className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs outline-none focus:border-sky-500 dark:border-slate-700 dark:bg-slate-950"
                />
              ) : null}
            </div>
          );
        })}
      </div>

      {error ? <p className="text-rose-500">{error}</p> : null}

      <div className="flex justify-end">
        <button
          type="submit"
          disabled={busy}
          className="rounded-lg bg-sky-600 px-3.5 py-1.5 font-semibold text-white hover:bg-sky-700 disabled:opacity-50"
        >
          {busy ? 'Sending...' : 'Submit Answer'}
        </button>
      </div>
    </form>
  );
}

function ToolsUsedSection({ tools }: { tools: string[] }) {
  const [open, setOpen] = useState(false);
  if (tools.length === 0) return null;

  return (
    <div className="mb-3 rounded-lg border border-slate-200 bg-slate-50/80 px-3 py-2 text-xs dark:border-slate-800 dark:bg-slate-900/60">
      <button
        type="button"
        onClick={() => setOpen((prev) => !prev)}
        className="flex w-full items-center justify-between text-left font-medium text-slate-600 dark:text-slate-300"
      >
        <span className="inline-flex items-center gap-1.5">
          <Wrench className="h-3.5 w-3.5 text-orange-500" />
          Tools used ({tools.length})
        </span>
        {open ? <ChevronDown className="h-3.5 w-3.5" /> : <ChevronRight className="h-3.5 w-3.5" />}
      </button>
      {open ? (
        <ul className="mt-2 space-y-1 border-t border-slate-200 pt-2 font-mono text-[11px] text-slate-600 dark:border-slate-800 dark:text-slate-400">
          {tools.map((tool, idx) => (
            <li key={`${idx}-${tool}`} className="break-all">
              • {tool}
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}

export function PlaygroundPage() {
  const { pkm, updatePreferences, upsertNote } = useVault();
  const {
    connectionStatus,
    connectionError,
    serverVersion,
    resolvedBaseUrl,
    password,
    setPassword,
    models,
    selectedModel,
    setSelectedModel,
    sessionId,
    sessions,
    sessionsLoading,
    messages,
    savedMessageIds,
    markMessageSaved,
    isStreaming,
    streamingText,
    activeToolStatus,
    activeToolEvents,
    streamError,
    pendingPermissions,
    pendingQuestions,
    draftMode: mode,
    draftCode: code,
    draftQuestion: question,
    setDraftMode: setMode,
    setDraftCode: setCode,
    setDraftQuestion: setQuestion,
    checkConnection,
    refreshSessions,
    switchSession,
    deleteSession,
    restoreHiddenSessions,
    sendPrompt,
    cancelActivePrompt,
    newSession,
    answerPermission,
    answerQuestion,
    dismissQuestion,
  } = usePlayground();

  const [showConnectionSettings, setShowConnectionSettings] = useState(false);
  const [showSessionsDrawer, setShowSessionsDrawer] = useState(false);
  const [deletingSessionId, setDeletingSessionId] = useState<string | null>(null);
  const [sessionActionError, setSessionActionError] = useState<string | null>(null);
  const [copiedCmd, setCopiedCmd] = useState<string | null>(null);
  const [busyPermissionId, setBusyPermissionId] = useState<string | null>(null);
  const [permissionError, setPermissionError] = useState<{ requestId: string; message: string } | null>(null);

  const activePreset = useMemo(() => getPlaygroundPreset(mode), [mode]);
  const canSubmit = canSubmitPlaygroundInput(mode, code, question) && !isStreaming && Boolean(resolvedBaseUrl);

  const origin = typeof window !== 'undefined' ? window.location.origin : 'http://localhost:5173';
  const isDevServer = Boolean((import.meta as ImportMeta & { env?: { DEV?: boolean } }).env?.DEV);
  const directCorsCommand = `opencode serve --cors ${origin}`;
  const devServeCommand = 'opencode serve';

  const handleCopyCommand = async (cmd: string) => {
    const ok = await copyToClipboard(cmd);
    if (!ok) return;
    setCopiedCmd(cmd);
    window.setTimeout(() => {
      setCopiedCmd((prev) => (prev === cmd ? null : prev));
    }, 1800);
  };

  const handleSubmit = async (e?: React.FormEvent) => {
    e?.preventDefault();
    if (!canSubmit) return;
    const submittedCode = code;
    const submittedQuestion = question;
    setQuestion('');
    await sendPrompt({
      mode,
      code: submittedCode,
      question: submittedQuestion,
    });
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
      e.preventDefault();
      void handleSubmit();
    }
  };

  const handleSaveToNotes = (msgId: string, body: string, msgMode?: PlaygroundMode) => {
    const firstLine = body
      .split('\n')
      .map((line) => line.replace(/^#+\s*/, '').trim())
      .find(Boolean);
    const title = firstLine ? firstLine.slice(0, 72) : 'OpenCode Playground Explanation';
    const noteMode = msgMode ?? mode;
    upsertNote({
      title,
      body,
      targetType: 'general',
      targetId: 'general',
      tags: ['playground', noteMode],
    });
    markMessageSaved(msgId);
  };

  const handlePermissionDecision = async (requestId: string, reply: 'once' | 'always' | 'reject') => {
    setBusyPermissionId(requestId);
    setPermissionError(null);
    try {
      await answerPermission(requestId, reply);
    } catch (err) {
      setPermissionError({
        requestId,
        message: err instanceof Error ? err.message : 'Failed to send permission reply.',
      });
    } finally {
      setBusyPermissionId(null);
    }
  };

  const handleDeleteSession = async (targetSessionId: string) => {
    setDeletingSessionId(targetSessionId);
    setSessionActionError(null);
    try {
      await deleteSession(targetSessionId);
    } catch (err) {
      setSessionActionError(err instanceof Error ? err.message : 'Failed to delete session.');
    } finally {
      setDeletingSessionId(null);
    }
  };

  if (!pkm.preferences.enableOpencode) {
    return (
      <div className="mx-auto max-w-3xl space-y-4 rounded-xl border border-slate-200 bg-white p-6 dark:border-slate-800 dark:bg-[#0f1523]">
        <div className="flex items-center gap-2 text-lg font-semibold text-slate-900 dark:text-white">
          <Sparkles className="h-5 w-5 text-orange-500" />
          AI Rust Playground is Hidden
        </div>
        <p className="text-sm text-slate-600 dark:text-slate-400">
          OpenCode AI Playground is currently disabled in your RustVault preferences.
        </p>
        <Link
          to="/settings"
          className="inline-flex items-center gap-1.5 rounded-lg bg-orange-500 px-4 py-2 text-xs font-semibold text-white hover:bg-orange-600"
        >
          Enable in Settings
        </Link>
      </div>
    );
  }

  return (
    <div className="mx-auto max-w-5xl space-y-6">
      {/* Header & Connection Controls */}
      <div className="flex flex-wrap items-start justify-between gap-4 border-b border-slate-200 pb-4 dark:border-slate-800">
        <div>
          <div className="flex items-center gap-2.5">
            <Sparkles className="h-5 w-5 text-orange-500" />
            <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">
              AI Rust Playground
            </h1>
            <StatusPill status={connectionStatus} version={serverVersion} />
          </div>
          <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
            Send a Rust code snippet, method signature, or compiler question to your local OpenCode server.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={() => void checkConnection()}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 hover:border-orange-500/50 dark:border-slate-700 dark:bg-[#0f1523] dark:text-slate-200"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${connectionStatus === 'checking' ? 'animate-spin' : ''}`} />
            Retry
          </button>

          <button
            type="button"
            onClick={() => {
              const next = !showSessionsDrawer;
              setShowSessionsDrawer(next);
              if (next) void refreshSessions();
            }}
            className={`inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium transition ${
              showSessionsDrawer
                ? 'border-orange-500 bg-orange-500/15 text-orange-600 dark:text-orange-300'
                : 'border-slate-200 bg-white text-slate-700 hover:border-orange-500/50 dark:border-slate-700 dark:bg-[#0f1523] dark:text-slate-200'
            }`}
          >
            <History className="h-3.5 w-3.5" />
            Sessions{sessions.length > 0 ? ` (${sessions.length})` : ''}
          </button>

          <button
            type="button"
            onClick={() => setShowConnectionSettings((prev) => !prev)}
            className={`inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium transition ${
              showConnectionSettings
                ? 'border-orange-500 bg-orange-500/15 text-orange-600 dark:text-orange-300'
                : 'border-slate-200 bg-white text-slate-700 hover:border-orange-500/50 dark:border-slate-700 dark:bg-[#0f1523] dark:text-slate-200'
            }`}
          >
            <Settings2 className="h-3.5 w-3.5" />
            Connection
          </button>

          {isStreaming ? (
            <button
              type="button"
              onClick={cancelActivePrompt}
              className="inline-flex items-center gap-1.5 rounded-lg border border-rose-500/40 bg-rose-500/10 px-3 py-1.5 text-xs font-medium text-rose-600 hover:bg-rose-500/20 dark:text-rose-300"
            >
              <Square className="h-3.5 w-3.5" />
              Stop
            </button>
          ) : null}

          <button
            type="button"
            onClick={newSession}
            disabled={messages.length === 0 && !sessionId && !isStreaming}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 hover:border-orange-500/50 disabled:opacity-40 dark:border-slate-700 dark:bg-[#0f1523] dark:text-slate-200"
          >
            <RotateCcw className="h-3.5 w-3.5" />
            New Session
          </button>

          {sessionId ? (
            <button
              type="button"
              onClick={() => void handleDeleteSession(sessionId)}
              disabled={deletingSessionId === sessionId}
              className="inline-flex items-center gap-1.5 rounded-lg border border-rose-500/30 bg-white px-3 py-1.5 text-xs font-medium text-rose-600 hover:bg-rose-500/10 disabled:opacity-40 dark:bg-[#0f1523] dark:text-rose-300"
            >
              {deletingSessionId === sessionId ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <Trash2 className="h-3.5 w-3.5" />
              )}
              Delete Session
            </button>
          ) : null}
        </div>
      </div>

      {/* Collapsible Past Sessions Switcher */}
      {showSessionsDrawer ? (
        <section className="space-y-3 rounded-xl border border-slate-200 bg-white p-4 text-xs dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="font-semibold text-slate-800 dark:text-slate-100">
              Recent OpenCode Sessions
            </div>
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={() => {
                  newSession();
                  setShowSessionsDrawer(false);
                }}
                className="inline-flex items-center gap-1 rounded border border-slate-200 px-2 py-1 text-[11px] text-slate-600 hover:border-orange-500/50 dark:border-slate-700 dark:text-slate-300"
              >
                <RotateCcw className="h-3 w-3" />
                New
              </button>
              <button
                type="button"
                onClick={() => void restoreHiddenSessions()}
                className="inline-flex items-center gap-1 rounded border border-slate-200 px-2 py-1 text-[11px] text-slate-600 hover:border-orange-500/50 dark:border-slate-700 dark:text-slate-300"
              >
                Show All
              </button>
              <button
                type="button"
                onClick={() => void refreshSessions()}
                disabled={sessionsLoading}
                className="inline-flex items-center gap-1 rounded border border-slate-200 px-2 py-1 text-[11px] text-slate-600 hover:border-orange-500/50 disabled:opacity-50 dark:border-slate-700 dark:text-slate-300"
              >
                <RefreshCw className={`h-3 w-3 ${sessionsLoading ? 'animate-spin' : ''}`} />
                Refresh
              </button>
            </div>
          </div>

          {sessionActionError ? <p className="text-rose-500">{sessionActionError}</p> : null}

          {sessions.length === 0 ? (
            <p className="text-slate-500 dark:text-slate-400">
              {sessionsLoading ? 'Loading sessions...' : 'No saved sessions found on the server yet.'}
            </p>
          ) : (
            <div className="grid max-h-56 gap-2 overflow-y-auto sm:grid-cols-2">
              {sessions.map((sess) => {
                const isActive = sess.id === sessionId;
                const isDeleting = deletingSessionId === sess.id;
                return (
                  <div
                    key={sess.id}
                    className={`flex items-center justify-between gap-2 rounded-lg border px-3 py-2 transition ${
                      isActive
                        ? 'border-orange-500 bg-orange-500/12 text-orange-700 dark:text-orange-200'
                        : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-orange-500/50 dark:border-slate-800 dark:bg-slate-900 dark:text-slate-300'
                    }`}
                  >
                    <button
                      type="button"
                      onClick={() => {
                        void switchSession(sess.id);
                        setShowSessionsDrawer(false);
                      }}
                      className="min-w-0 flex-1 text-left"
                    >
                      <div className="truncate font-mono text-[11px] font-semibold">{sess.id}</div>
                      <div className="mt-0.5 truncate text-[10px] text-slate-500 dark:text-slate-400">
                        Updated {new Date(sess.updatedAt).toLocaleString()}
                        {sess.modelLabel ? ` • ${sess.modelLabel}` : ''}
                      </div>
                    </button>
                    <div className="flex shrink-0 items-center gap-1.5">
                      {isActive ? <Badge variant="accent">Active</Badge> : null}
                      <button
                        type="button"
                        disabled={isDeleting}
                        onClick={() => void handleDeleteSession(sess.id)}
                        aria-label={`Delete session ${sess.id}`}
                        className="rounded p-1 text-slate-400 transition hover:bg-rose-500/10 hover:text-rose-500 disabled:opacity-50"
                      >
                        {isDeleting ? <Loader2 className="h-3.5 w-3.5 animate-spin" /> : <Trash2 className="h-3.5 w-3.5" />}
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </section>
      ) : null}

      {/* Collapsible Connection & Model Panel */}
      {showConnectionSettings ? (
        <section className="space-y-4 rounded-xl border border-slate-200 bg-white p-4 text-xs dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
            <label className="space-y-1">
              <span className="block font-medium text-slate-600 dark:text-slate-400">Connection Mode</span>
              <select
                value={pkm.preferences.opencodeConnectionMode}
                onChange={(e) =>
                  updatePreferences({
                    opencodeConnectionMode: e.target.value as OpencodeConnectionMode,
                  })
                }
                className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 dark:border-slate-700 dark:bg-slate-900"
              >
                <option value="auto">Auto ({isDevServer ? 'Same-Origin Proxy' : 'Direct URL'})</option>
                <option value="proxy">Same-Origin Proxy (/api/opencode)</option>
                <option value="direct">Direct Server URL</option>
              </select>
            </label>

            <label className="space-y-1">
              <span className="block font-medium text-slate-600 dark:text-slate-400">Direct Server URL</span>
              <input
                type="url"
                value={pkm.preferences.opencodeBaseUrl}
                onChange={(e) => updatePreferences({ opencodeBaseUrl: e.target.value })}
                placeholder="http://localhost:4096"
                className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 font-mono outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-slate-900"
              />
            </label>

            <label className="space-y-1">
              <span className="block font-medium text-slate-600 dark:text-slate-400">
                Server Password (tab session only)
              </span>
              <input
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="Optional OPENCODE_SERVER_PASSWORD"
                className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-slate-900"
              />
            </label>

            <label className="space-y-1">
              <span className="block font-medium text-slate-600 dark:text-slate-400">Model</span>
              <select
                value={selectedModel}
                onChange={(e) => setSelectedModel(e.target.value)}
                className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 dark:border-slate-700 dark:bg-slate-900"
              >
                <option value="">Server Default</option>
                {models.map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.label}
                  </option>
                ))}
              </select>
            </label>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-2.5 text-[11px] text-slate-500 dark:border-slate-800 dark:text-slate-400">
            <span>
              Active endpoint: <code className="font-mono">{resolvedBaseUrl || 'Invalid URL'}</code>
            </span>
            {sessionId ? (
              <span>
                Session: <code className="font-mono">{sessionId}</code>
              </span>
            ) : (
              <span>Session starts automatically on first prompt</span>
            )}
          </div>
        </section>
      ) : null}

      {/* Disconnected / Setup Guidance Banner */}
      {connectionStatus !== 'connected' ? (
        <section className="rounded-xl border border-amber-500/30 bg-amber-500/5 p-4 text-xs">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div className="space-y-1.5">
              <div className="flex items-center gap-2 font-semibold text-amber-800 dark:text-amber-300">
                <PlugZap className="h-4 w-4" />
                {connectionStatus === 'auth_required'
                  ? 'OpenCode server requires authentication'
                  : 'Connect a local OpenCode server to send prompts'}
              </div>
              <p className="text-slate-600 dark:text-slate-400">
                {connectionError ??
                  'Start OpenCode locally and click Retry. RustVault continues working offline even when OpenCode is stopped.'}
              </p>
            </div>
            {connectionStatus === 'auth_required' ? (
              <button
                type="button"
                onClick={() => setShowConnectionSettings(true)}
                className="rounded-lg border border-amber-500/40 bg-amber-500/15 px-3 py-1.5 font-medium text-amber-800 dark:text-amber-200"
              >
                Enter Password
              </button>
            ) : null}
          </div>

          <div className="mt-3 grid gap-2 sm:grid-cols-2">
            {[
              {
                label: 'Same-origin proxy (/api/opencode)',
                cmd: devServeCommand,
              },
              {
                label: 'Direct browser access (preview / Docker / custom port)',
                cmd: directCorsCommand,
              },
            ].map((item) => (
              <div
                key={item.label}
                className="flex items-center justify-between gap-2 rounded-lg border border-slate-200 bg-white px-3 py-2 dark:border-slate-800 dark:bg-[#0b101b]"
              >
                <div className="min-w-0">
                  <div className="text-[10px] font-medium uppercase tracking-wider text-slate-400">
                    {item.label}
                  </div>
                  <code className="block truncate font-mono text-[11px] text-slate-800 dark:text-slate-200">
                    {item.cmd}
                  </code>
                </div>
                <button
                  type="button"
                  onClick={() => void handleCopyCommand(item.cmd)}
                  className="inline-flex shrink-0 items-center gap-1 rounded border border-slate-200 px-2 py-1 text-[11px] text-slate-600 hover:border-orange-500/50 dark:border-slate-700 dark:text-slate-300"
                >
                  {copiedCmd === item.cmd ? (
                    <>
                      <Check className="h-3 w-3 text-emerald-500" /> Copied
                    </>
                  ) : (
                    <>
                      <Copy className="h-3 w-3" /> Copy
                    </>
                  )}
                </button>
              </div>
            ))}
          </div>
        </section>
      ) : null}

      {/* Prompt & Snippet Composer */}
      <form
        onSubmit={(e) => void handleSubmit(e)}
        className="space-y-4 rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]"
      >
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex flex-wrap gap-1.5">
            {PLAYGROUND_PRESETS.map((preset) => (
              <button
                key={preset.id}
                type="button"
                onClick={() => setMode(preset.id)}
                className={`rounded-lg border px-3 py-1.5 text-xs font-medium transition ${
                  mode === preset.id
                    ? 'border-orange-500 bg-orange-500/15 text-orange-600 dark:text-orange-300'
                    : 'border-slate-200 bg-slate-50 text-slate-600 hover:border-slate-300 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-300'
                }`}
              >
                {preset.label}
              </button>
            ))}
          </div>

          {models.length > 0 ? (
            <select
              aria-label="Select model"
              value={selectedModel}
              onChange={(e) => setSelectedModel(e.target.value)}
              className="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs dark:border-slate-700 dark:bg-slate-900"
            >
              <option value="">Server Default Model</option>
              {models.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.label}
                </option>
              ))}
            </select>
          ) : null}
        </div>

        <p className="text-xs text-slate-500 dark:text-slate-400">{activePreset.description}</p>

        <div className="space-y-1.5">
          <div className="flex items-center justify-between text-xs">
            <label htmlFor="playground-code" className="font-medium text-slate-700 dark:text-slate-300">
              Rust Snippet or Method Signature
            </label>
            {code ? (
              <button
                type="button"
                onClick={() => setCode('')}
                className="text-[11px] text-slate-400 hover:text-slate-600 dark:hover:text-slate-200"
              >
                Clear code
              </button>
            ) : null}
          </div>
          <textarea
            id="playground-code"
            rows={6}
            value={code}
            onChange={(e) => setCode(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder={activePreset.codePlaceholder}
            spellCheck={false}
            className="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-xs leading-relaxed text-slate-800 outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-[#0b101b] dark:text-slate-100"
          />
        </div>

        <div className="space-y-1.5">
          <label htmlFor="playground-question" className="block text-xs font-medium text-slate-700 dark:text-slate-300">
            Question or Follow-up Instructions
          </label>
          <textarea
            id="playground-question"
            rows={2}
            value={question}
            onChange={(e) => setQuestion(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder={activePreset.questionPlaceholder}
            className="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs leading-relaxed text-slate-800 outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-[#0b101b] dark:text-slate-100"
          />
        </div>

        <div className="flex flex-wrap items-center justify-between gap-3">
          <span className="text-[11px] text-slate-400">Tip: Press Ctrl+Enter (or Cmd+Enter) to send</span>
          <button
            type="submit"
            disabled={!canSubmit}
            className="inline-flex items-center gap-2 rounded-lg bg-orange-500 px-4 py-2 text-xs font-semibold text-white transition hover:bg-orange-600 disabled:cursor-not-allowed disabled:opacity-45"
          >
            {isStreaming ? (
              <>
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
                Explaining...
              </>
            ) : (
              <>
                <Send className="h-3.5 w-3.5" />
                Send to OpenCode
              </>
            )}
          </button>
        </div>
      </form>

      {/* Inline Tool Permission Requests */}
      {pendingPermissions.length > 0 ? (
        <section className="space-y-3">
          {pendingPermissions.map((perm) => {
            const busy = busyPermissionId === perm.id;
            const metaEntries = formatPermissionMetadata(perm.metadata);
            const scopedError = permissionError?.requestId === perm.id ? permissionError.message : null;
            return (
              <div
                key={perm.id}
                className="rounded-xl border border-amber-500/40 bg-amber-500/10 p-4 text-xs"
              >
                <div className="flex flex-wrap items-start justify-between gap-3">
                  <div className="space-y-1">
                    <div className="flex items-center gap-2 font-semibold text-amber-800 dark:text-amber-200">
                      <ShieldAlert className="h-4 w-4" />
                      OpenCode Permission Requested: <code className="font-mono">{perm.permission}</code>
                    </div>
                    {perm.patterns.length > 0 ? (
                      <div className="flex flex-wrap gap-1.5 pt-1">
                        {perm.patterns.map((pattern, idx) => (
                          <code
                            key={`${perm.id}-${idx}`}
                            className="rounded bg-white/80 px-2 py-0.5 font-mono text-[11px] text-slate-800 dark:bg-slate-900 dark:text-slate-200"
                          >
                            {pattern}
                          </code>
                        ))}
                      </div>
                    ) : null}
                    {metaEntries.length > 0 ? (
                      <div className="mt-1.5 space-y-1 rounded-lg border border-amber-500/20 bg-white/70 p-2 font-mono text-[11px] text-slate-700 dark:bg-slate-900/80 dark:text-slate-300">
                        {metaEntries.map((entry) => (
                          <div key={entry.key} className="break-all">
                            <span className="font-semibold text-slate-500 dark:text-slate-400">{entry.key}:</span>{' '}
                            {entry.value}
                          </div>
                        ))}
                      </div>
                    ) : null}
                  </div>

                  <div className="flex flex-wrap gap-2">
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => void handlePermissionDecision(perm.id, 'once')}
                      className="rounded-lg bg-emerald-600 px-3 py-1.5 font-medium text-white hover:bg-emerald-700 disabled:opacity-50"
                    >
                      Allow Once
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => void handlePermissionDecision(perm.id, 'always')}
                      className="rounded-lg border border-emerald-500/40 bg-emerald-500/15 px-3 py-1.5 font-medium text-emerald-700 hover:bg-emerald-500/25 disabled:opacity-50 dark:text-emerald-200"
                    >
                      Always Allow
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => void handlePermissionDecision(perm.id, 'reject')}
                      className="rounded-lg border border-rose-500/40 bg-rose-500/15 px-3 py-1.5 font-medium text-rose-700 hover:bg-rose-500/25 disabled:opacity-50 dark:text-rose-200"
                    >
                      Reject
                    </button>
                  </div>
                </div>
                {scopedError ? <p className="mt-2 text-rose-500">{scopedError}</p> : null}
              </div>
            );
          })}
        </section>
      ) : null}

      {/* Inline Interactive Questions */}
      {pendingQuestions.length > 0 ? (
        <section className="space-y-3">
          {pendingQuestions.map((pq) => (
            <QuestionPromptCard
              key={pq.id}
              pending={pq}
              onSubmit={answerQuestion}
              onDismiss={dismissQuestion}
            />
          ))}
        </section>
      ) : null}

      {/* Conversation Thread */}
      {messages.length === 0 && !isStreaming ? (
        <section className="rounded-xl border border-dashed border-slate-300 bg-white/60 p-5 dark:border-slate-800 dark:bg-[#0f1523]/50">
          <div className="text-xs font-semibold uppercase tracking-wider text-slate-400">
            Quick Starter Examples
          </div>
          <div className="mt-3 grid gap-3 sm:grid-cols-3">
            {STARTER_EXAMPLES.map((ex) => (
              <button
                key={ex.label}
                type="button"
                onClick={() => {
                  setMode(ex.mode);
                  setCode(ex.code);
                  setQuestion(ex.question);
                }}
                className="rounded-lg border border-slate-200 bg-white p-3 text-left transition hover:border-orange-500/50 dark:border-slate-800 dark:bg-[#0b101b]"
              >
                <div className="text-xs font-semibold text-slate-800 dark:text-slate-100">{ex.label}</div>
                <p className="mt-1 line-clamp-2 text-[11px] text-slate-500 dark:text-slate-400">{ex.question}</p>
              </button>
            ))}
          </div>
        </section>
      ) : (
        <section className="space-y-4">
          {messages.map((msg) => {
            if (msg.role === 'user') {
              return (
                <div
                  key={msg.id}
                  className="rounded-xl border border-slate-200 bg-slate-50 p-4 dark:border-slate-800 dark:bg-[#0d1320]"
                >
                  <div className="mb-2 flex items-center justify-between gap-2 text-xs">
                    <div className="flex items-center gap-2">
                      <Badge variant="accent">You</Badge>
                      {msg.mode ? <Badge>{getPlaygroundPreset(msg.mode).label}</Badge> : null}
                    </div>
                    <span className="text-[11px] text-slate-400">
                      {new Date(msg.createdAt).toLocaleTimeString()}
                    </span>
                  </div>
                  {msg.code ? (
                    <CodeBlock code={msg.code} language="rust" compact />
                  ) : !msg.question ? (
                    <MarkdownRenderer markdown={msg.text} />
                  ) : null}
                  {msg.question ? (
                    <p className="mt-2 whitespace-pre-wrap text-sm text-slate-700 dark:text-slate-200">
                      {msg.question}
                    </p>
                  ) : null}
                </div>
              );
            }

            const isSaved = Boolean(savedMessageIds[msg.id]);
            return (
              <div
                key={msg.id}
                className="rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]"
              >
                <div className="mb-3 flex items-center justify-between gap-2 border-b border-slate-100 pb-2 text-xs dark:border-slate-800">
                  <div className="flex items-center gap-2">
                    <Badge variant="success">OpenCode</Badge>
                    <span className="text-[11px] text-slate-400">
                      {new Date(msg.createdAt).toLocaleTimeString()}
                    </span>
                  </div>
                  {msg.text ? (
                    <button
                      type="button"
                      onClick={() => handleSaveToNotes(msg.id, msg.text, msg.mode)}
                      disabled={isSaved}
                      className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 px-2.5 py-1 text-[11px] font-medium text-slate-600 hover:border-orange-500/50 disabled:text-emerald-500 dark:border-slate-700 dark:text-slate-300"
                    >
                      {isSaved ? (
                        <>
                          <Check className="h-3.5 w-3.5" /> Saved to My Notes
                        </>
                      ) : (
                        <>
                          <BookmarkPlus className="h-3.5 w-3.5 text-orange-500" /> Save to My Notes
                        </>
                      )}
                    </button>
                  ) : null}
                </div>

                {msg.toolsUsed && msg.toolsUsed.length > 0 ? <ToolsUsedSection tools={msg.toolsUsed} /> : null}

                {msg.error ? (
                  <div className="mb-3 flex items-start gap-2 rounded-lg border border-rose-500/30 bg-rose-500/10 p-3 text-xs text-rose-700 dark:text-rose-300">
                    <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" />
                    <span>{msg.error}</span>
                  </div>
                ) : null}

                {msg.text ? <MarkdownRenderer markdown={msg.text} /> : null}
              </div>
            );
          })}

          {isStreaming ? (
            <div className="rounded-xl border border-orange-500/30 bg-white p-5 dark:bg-[#0f1523]">
              <div className="mb-3 flex items-center gap-2 text-xs font-medium text-orange-600 dark:text-orange-300">
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
                OpenCode is responding...
              </div>
              {activeToolEvents.length > 0 ? <ToolsUsedSection tools={activeToolEvents} /> : null}
              {streamError ? (
                <div className="mb-3 rounded-lg border border-rose-500/30 bg-rose-500/10 p-3 text-xs text-rose-600 dark:text-rose-300">
                  {streamError}
                </div>
              ) : null}
              {streamingText ? (
                <MarkdownRenderer markdown={streamingText} />
              ) : (
                <p className="text-xs text-slate-400">{activeToolStatus ?? 'Waiting for explanation...'}</p>
              )}
            </div>
          ) : null}
        </section>
      )}
    </div>
  );
}
