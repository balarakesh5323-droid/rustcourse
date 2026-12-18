import React, { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from 'react';
import { useVault } from '@/context/VaultContext';
import {
  loadStoredServerPassword,
  loadStoredSessionId,
  resolveOpencodeBaseUrl,
  saveStoredServerPassword,
  saveStoredSessionId,
} from '@/lib/opencodeConfig';
import {
  abortOpencodeSession,
  checkOpencodeHealth,
  clearHiddenSessionIds,
  createInitialStreamState,
  createOpencodeSession,
  deleteOpencodeSession,
  fetchOpencodeModels,
  fetchOpencodeSessions,
  fetchPendingPermissions,
  fetchPendingQuestions,
  fetchSessionMessages,
  isPromptBusy,
  mergePendingPermissions,
  mergePendingQuestions,
  reduceStreamEvent,
  rejectQuestion,
  replyToPermission,
  replyToQuestion,
  sendSessionPrompt,
  subscribeSessionEvents,
  type OpencodeHealthResult,
  type OpencodeModelOption,
  type OpencodeSessionSummary,
  type PendingPermission,
  type PendingQuestion,
  type PlaygroundMessage,
  type StreamEventState,
} from '@/lib/opencodeClient';
import { buildPlaygroundPrompt, canSubmitPlaygroundInput, type PlaygroundMode } from '@/lib/opencodePrompts';

export type PlaygroundConnectionStatus = OpencodeHealthResult['status'] | 'checking';

interface PlaygroundContextValue {
  connectionStatus: PlaygroundConnectionStatus;
  connectionError: string | null;
  serverVersion: string | null;
  resolvedBaseUrl: string;
  password: string;
  setPassword: (pw: string) => void;
  models: OpencodeModelOption[];
  selectedModel: string;
  setSelectedModel: (modelId: string) => void;
  sessionId: string | null;
  sessions: OpencodeSessionSummary[];
  sessionsLoading: boolean;
  messages: PlaygroundMessage[];
  savedMessageIds: Record<string, boolean>;
  markMessageSaved: (messageId: string) => void;
  isStreaming: boolean;
  streamingText: string;
  activeToolStatus: string | null;
  activeToolEvents: string[];
  streamError: string | null;
  pendingPermissions: PendingPermission[];
  pendingQuestions: PendingQuestion[];
  draftMode: PlaygroundMode;
  draftCode: string;
  draftQuestion: string;
  setDraftMode: (mode: PlaygroundMode) => void;
  setDraftCode: (code: string) => void;
  setDraftQuestion: (question: string) => void;
  openSnippetInPlayground: (input: { code: string; mode?: PlaygroundMode; question?: string }) => void;
  checkConnection: () => Promise<void>;
  refreshSessions: () => Promise<void>;
  switchSession: (nextSessionId: string) => Promise<void>;
  deleteSession: (targetSessionId: string) => Promise<{ deletedOnServer: boolean; hiddenLocally: boolean }>;
  restoreHiddenSessions: () => Promise<void>;
  sendPrompt: (input: { mode: PlaygroundMode; code: string; question: string }) => Promise<void>;
  cancelActivePrompt: () => void;
  newSession: () => void;
  answerPermission: (requestId: string, reply: 'once' | 'always' | 'reject') => Promise<void>;
  answerQuestion: (requestId: string, answers: Array<Array<string>>) => Promise<void>;
  dismissQuestion: (requestId: string) => Promise<void>;
}

const PlaygroundContext = createContext<PlaygroundContextValue | null>(null);

function makeLocalId(prefix: string): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return `${prefix}-${crypto.randomUUID()}`;
  }
  return `${prefix}-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
}

export function PlaygroundProvider({ children }: { children: React.ReactNode }) {
  const { pkm, updatePreferences } = useVault();
  const { enableOpencode, opencodeConnectionMode, opencodeBaseUrl, opencodeModel } = pkm.preferences;

  const [password, setPasswordState] = useState<string>(() => loadStoredServerPassword());
  const [connectionStatus, setConnectionStatus] = useState<PlaygroundConnectionStatus>('checking');
  const [connectionError, setConnectionError] = useState<string | null>(null);
  const [serverVersion, setServerVersion] = useState<string | null>(null);
  const [models, setModels] = useState<OpencodeModelOption[]>([]);
  const [sessionId, setSessionId] = useState<string | null>(() => loadStoredSessionId());
  const [sessions, setSessions] = useState<OpencodeSessionSummary[]>([]);
  const [sessionsLoading, setSessionsLoading] = useState(false);
  const [messages, setMessages] = useState<PlaygroundMessage[]>([]);
  const [savedMessageIds, setSavedMessageIds] = useState<Record<string, boolean>>({});
  const [streamState, setStreamState] = useState<StreamEventState>(() => createInitialStreamState(false));
  const [isPromptInFlight, setIsPromptInFlight] = useState(false);
  const [draftMode, setDraftMode] = useState<PlaygroundMode>('explain-syntax');
  const [draftCode, setDraftCode] = useState('');
  const [draftQuestion, setDraftQuestion] = useState('');

  const streamStateRef = useRef<StreamEventState>(streamState);
  streamStateRef.current = streamState;

  const sessionIdRef = useRef<string | null>(sessionId);
  sessionIdRef.current = sessionId;

  const activeRunIdRef = useRef(0);
  const checkRunIdRef = useRef(0);
  const abortControllerRef = useRef<AbortController | null>(null);
  const rehydratedKeyRef = useRef<string | null>(null);
  const lastBaseUrlRef = useRef<string | null>(null);

  const resolved = useMemo(
    () => resolveOpencodeBaseUrl(opencodeConnectionMode, opencodeBaseUrl),
    [opencodeConnectionMode, opencodeBaseUrl],
  );
  const resolvedBaseUrl = resolved.ok ? resolved.baseUrl : '';

  const setPassword = useCallback((pw: string) => {
    setPasswordState(pw);
    saveStoredServerPassword(pw);
  }, []);

  const setSelectedModel = useCallback(
    (modelId: string) => {
      updatePreferences({ opencodeModel: modelId });
    },
    [updatePreferences],
  );

  const markMessageSaved = useCallback((messageId: string) => {
    setSavedMessageIds((prev) => ({ ...prev, [messageId]: true }));
  }, []);

  const openSnippetInPlayground = useCallback(
    (input: { code: string; mode?: PlaygroundMode; question?: string }) => {
      setDraftMode(input.mode ?? 'explain-syntax');
      setDraftCode(input.code);
      setDraftQuestion(input.question ?? '');
    },
    [],
  );

  // Reset stale session pointer and thread if the user switches to a different OpenCode server URL.
  useEffect(() => {
    if (!resolvedBaseUrl) return;
    if (lastBaseUrlRef.current !== null && lastBaseUrlRef.current !== resolvedBaseUrl) {
      activeRunIdRef.current += 1;
      abortControllerRef.current?.abort();
      abortControllerRef.current = null;
      rehydratedKeyRef.current = null;
      setSessionId(null);
      saveStoredSessionId(null);
      setMessages([]);
      setSavedMessageIds({});
      setSessions([]);
      setStreamState(createInitialStreamState(false));
      setIsPromptInFlight(false);
    }
    lastBaseUrlRef.current = resolvedBaseUrl;
  }, [resolvedBaseUrl]);

  const refreshSessions = useCallback(async () => {
    if (!enableOpencode || !resolved.ok) return;
    setSessionsLoading(true);
    try {
      const list = await fetchOpencodeSessions({ baseUrl: resolved.baseUrl, password });
      setSessions(list);
    } catch {
      // Keep prior sessions list on transient failure
    } finally {
      setSessionsLoading(false);
    }
  }, [enableOpencode, password, resolved]);

  const checkConnection = useCallback(async () => {
    if (!enableOpencode) return;
    const checkId = ++checkRunIdRef.current;

    if (!resolved.ok) {
      setConnectionStatus('error');
      setConnectionError(resolved.error);
      setServerVersion(null);
      setModels([]);
      return;
    }

    setConnectionStatus('checking');
    setConnectionError(null);
    const connection = { baseUrl: resolved.baseUrl, password };
    const health = await checkOpencodeHealth(connection);
    if (checkRunIdRef.current !== checkId) return;

    if (health.status !== 'connected') {
      setConnectionStatus(health.status);
      setConnectionError(health.error ?? 'Unable to connect to OpenCode server.');
      setServerVersion(null);
      setModels([]);
      return;
    }

    setConnectionStatus('connected');
    setConnectionError(null);
    setServerVersion(health.version ?? null);

    try {
      const [loadedModels, loadedSessions] = await Promise.all([
        fetchOpencodeModels(connection).catch(() => []),
        fetchOpencodeSessions(connection).catch(() => []),
      ]);
      if (checkRunIdRef.current !== checkId) return;
      setModels(loadedModels);
      setSessions(loadedSessions);
    } catch {
      if (checkRunIdRef.current !== checkId) return;
    }

    const currentSessionId = sessionIdRef.current;
    const rehydrateKey = currentSessionId ? `${resolved.baseUrl}::${currentSessionId}` : null;
    if (currentSessionId && rehydrateKey && rehydratedKeyRef.current !== rehydrateKey) {
      rehydratedKeyRef.current = rehydrateKey;
      try {
        const [history, pendingPerms, pendingQs] = await Promise.all([
          fetchSessionMessages(connection, currentSessionId),
          fetchPendingPermissions(connection, currentSessionId),
          fetchPendingQuestions(connection, currentSessionId),
        ]);
        if (checkRunIdRef.current !== checkId) return;
        setMessages((prev) => (prev.length === 0 ? history : prev));
        if (pendingPerms.length > 0 || pendingQs.length > 0) {
          setStreamState((prev) => ({
            ...prev,
            pendingPermissions: mergePendingPermissions(prev.pendingPermissions, pendingPerms),
            pendingQuestions: mergePendingQuestions(prev.pendingQuestions, pendingQs),
          }));
        }
      } catch {
        if (checkRunIdRef.current !== checkId) return;
        // Session may no longer exist on the server; clear stale local pointer
        rehydratedKeyRef.current = null;
        setSessionId(null);
        saveStoredSessionId(null);
      }
    }
  }, [enableOpencode, password, resolved]);

  useEffect(() => {
    if (!enableOpencode) return;
    const timer = window.setTimeout(() => {
      void checkConnection();
    }, 200);
    return () => window.clearTimeout(timer);
  }, [enableOpencode, checkConnection]);

  useEffect(() => {
    return () => {
      abortControllerRef.current?.abort();
    };
  }, []);

  const cancelActivePrompt = useCallback(() => {
    activeRunIdRef.current += 1;
    abortControllerRef.current?.abort();
    abortControllerRef.current = null;

    const partial = streamStateRef.current.streamingText.trim();
    if (partial) {
      setMessages((prev) => [
        ...prev,
        {
          id: makeLocalId('asst'),
          role: 'assistant',
          text: partial,
          ...(streamStateRef.current.toolEvents.length > 0
            ? { toolsUsed: streamStateRef.current.toolEvents }
            : {}),
          createdAt: new Date().toISOString(),
        },
      ]);
    }
    setStreamState(createInitialStreamState(false));
    setIsPromptInFlight(false);

    if (sessionId && resolved.ok) {
      void abortOpencodeSession({ baseUrl: resolved.baseUrl, password }, sessionId).catch(() => {});
    }
  }, [password, resolved, sessionId]);

  const newSession = useCallback(() => {
    const previousSessionId = sessionIdRef.current;
    const wasActive = isPromptBusy(streamStateRef.current.isStreaming, Boolean(abortControllerRef.current));

    activeRunIdRef.current += 1;
    abortControllerRef.current?.abort();
    abortControllerRef.current = null;
    rehydratedKeyRef.current = null;
    setSessionId(null);
    saveStoredSessionId(null);
    setMessages([]);
    setSavedMessageIds({});
    setStreamState(createInitialStreamState(false));
    setIsPromptInFlight(false);

    if (wasActive && previousSessionId && resolved.ok) {
      void abortOpencodeSession({ baseUrl: resolved.baseUrl, password }, previousSessionId).catch(() => {});
    }
  }, [password, resolved]);

  const switchSession = useCallback(
    async (nextSessionId: string) => {
      if (!resolved.ok || !nextSessionId.trim()) return;
      const previousSessionId = sessionIdRef.current;
      const wasActive = isPromptBusy(streamStateRef.current.isStreaming, Boolean(abortControllerRef.current));

      activeRunIdRef.current += 1;
      abortControllerRef.current?.abort();
      abortControllerRef.current = null;
      setIsPromptInFlight(false);
      setStreamState(createInitialStreamState(false));

      if (wasActive && previousSessionId && previousSessionId !== nextSessionId) {
        void abortOpencodeSession({ baseUrl: resolved.baseUrl, password }, previousSessionId).catch(() => {});
      }

      const connection = { baseUrl: resolved.baseUrl, password };
      rehydratedKeyRef.current = `${resolved.baseUrl}::${nextSessionId}`;
      setSessionId(nextSessionId);
      saveStoredSessionId(nextSessionId);
      setSavedMessageIds({});

      try {
        const [history, pendingPerms, pendingQs] = await Promise.all([
          fetchSessionMessages(connection, nextSessionId),
          fetchPendingPermissions(connection, nextSessionId),
          fetchPendingQuestions(connection, nextSessionId),
        ]);
        setMessages(history);
        setStreamState((prev) => ({
          ...prev,
          pendingPermissions: pendingPerms,
          pendingQuestions: pendingQs,
        }));
      } catch (err) {
        setMessages([
          {
            id: makeLocalId('err'),
            role: 'assistant',
            text: '',
            error: err instanceof Error ? err.message : 'Unable to load session history.',
            createdAt: new Date().toISOString(),
          },
        ]);
      }
    },
    [password, resolved],
  );

  const sendPrompt = useCallback(
    async (input: { mode: PlaygroundMode; code: string; question: string }) => {
      if (!canSubmitPlaygroundInput(input.mode, input.code, input.question)) return;
      if (isPromptBusy(streamStateRef.current.isStreaming, Boolean(abortControllerRef.current))) return;
      if (!resolved.ok) {
        setConnectionStatus('error');
        setConnectionError(resolved.error);
        return;
      }

      const runId = ++activeRunIdRef.current;
      const controller = new AbortController();
      abortControllerRef.current = controller;
      setIsPromptInFlight(true);

      const connection = { baseUrl: resolved.baseUrl, password };
      const promptText = buildPlaygroundPrompt(input);

      const userMsg: PlaygroundMessage = {
        id: makeLocalId('user'),
        role: 'user',
        text: promptText,
        mode: input.mode,
        code: input.code.trim() || undefined,
        question: input.question.trim() || undefined,
        createdAt: new Date().toISOString(),
      };
      setMessages((prev) => [...prev, userMsg]);
      setStreamState(createInitialStreamState(true));

      let activeSessionId = sessionId;
      let promptPollTimer: number | undefined;
      try {
        if (!activeSessionId) {
          activeSessionId = await createOpencodeSession(connection);
          if (activeRunIdRef.current !== runId) return;
          rehydratedKeyRef.current = `${resolved.baseUrl}::${activeSessionId}`;
          setSessionId(activeSessionId);
          saveStoredSessionId(activeSessionId);
          void refreshSessions();
        }

        const resolvedSessionId = activeSessionId;
        let resolveTurnSettled!: () => void;
        const settledPromise = new Promise<void>((resolve) => {
          resolveTurnSettled = resolve;
        });

        await new Promise<void>((resolveReady) => {
          const timeoutId = window.setTimeout(resolveReady, 250);
          void subscribeSessionEvents(
            connection,
            resolvedSessionId,
            (event) => {
              if (activeRunIdRef.current !== runId) return;
              setStreamState((prev) => {
                const next = reduceStreamEvent(prev, event, resolvedSessionId);
                if (prev.isStreaming && !next.isStreaming) {
                  resolveTurnSettled();
                }
                return next;
              });
            },
            controller.signal,
            () => {
              window.clearTimeout(timeoutId);
              resolveReady();
            },
          ).catch(() => {
            window.clearTimeout(timeoutId);
            resolveReady();
          });
        });

        if (activeRunIdRef.current !== runId || controller.signal.aborted) return;

        promptPollTimer = window.setInterval(() => {
          if (activeRunIdRef.current !== runId || controller.signal.aborted) return;
          void Promise.all([
            fetchPendingPermissions(connection, resolvedSessionId).catch(() => []),
            fetchPendingQuestions(connection, resolvedSessionId).catch(() => []),
          ]).then(([pendingPerms, pendingQs]) => {
            if (activeRunIdRef.current !== runId) return;
            if (pendingPerms.length === 0 && pendingQs.length === 0) return;
            setStreamState((prev) => ({
              ...prev,
              pendingPermissions: mergePendingPermissions(prev.pendingPermissions, pendingPerms),
              pendingQuestions: mergePendingQuestions(prev.pendingQuestions, pendingQs),
            }));
          });
        }, 1500);

        const result = await sendSessionPrompt(connection, {
          sessionID: resolvedSessionId,
          promptText,
          modelKey: opencodeModel || undefined,
          signal: controller.signal,
          settledPromise,
        });

        if (activeRunIdRef.current !== runId) return;
        setConnectionStatus('connected');
        setConnectionError(null);

        const finalText = result.text.trim() || streamStateRef.current.streamingText.trim();
        const turnError = result.error ?? streamStateRef.current.error ?? undefined;
        const toolsUsed =
          streamStateRef.current.toolEvents.length > 0
            ? streamStateRef.current.toolEvents
            : result.toolsUsed;
        if (finalText || turnError) {
          setMessages((prev) => [
            ...prev,
            {
              id: result.messageId ?? makeLocalId('asst'),
              role: 'assistant',
              text: finalText,
              mode: input.mode,
              ...(toolsUsed && toolsUsed.length > 0 ? { toolsUsed } : {}),
              ...(turnError ? { error: turnError } : {}),
              createdAt: new Date().toISOString(),
            },
          ]);
        }
        void refreshSessions();
      } catch (err) {
        if (activeRunIdRef.current !== runId || controller.signal.aborted) {
          return;
        }
        const message = err instanceof Error ? err.message : 'Failed to get response from OpenCode.';
        const fallbackPartial = streamStateRef.current.streamingText.trim();
        setMessages((prev) => [
          ...prev,
          {
            id: makeLocalId('err'),
            role: 'assistant',
            text: fallbackPartial || '',
            mode: input.mode,
            ...(streamStateRef.current.toolEvents.length > 0
              ? { toolsUsed: streamStateRef.current.toolEvents }
              : {}),
            error: message,
            createdAt: new Date().toISOString(),
          },
        ]);
      } finally {
        if (promptPollTimer !== undefined) {
          window.clearInterval(promptPollTimer);
        }
        if (activeRunIdRef.current === runId) {
          controller.abort();
          if (abortControllerRef.current === controller) {
            abortControllerRef.current = null;
          }
          setIsPromptInFlight(false);
          setStreamState((prev) => ({
            ...createInitialStreamState(false),
            pendingPermissions: prev.pendingPermissions,
            pendingQuestions: prev.pendingQuestions,
          }));
        }
      }
    },
    [opencodeModel, password, refreshSessions, resolved, sessionId],
  );

  const answerPermission = useCallback(
    async (requestId: string, reply: 'once' | 'always' | 'reject') => {
      const currentSessionId = sessionIdRef.current;
      if (!resolved.ok || !currentSessionId) return;
      const connection = { baseUrl: resolved.baseUrl, password };
      await replyToPermission(connection, currentSessionId, requestId, reply);
      setStreamState((prev) => ({
        ...prev,
        pendingPermissions: prev.pendingPermissions.filter((p) => p.id !== requestId),
      }));
    },
    [password, resolved],
  );

  const answerQuestion = useCallback(
    async (requestId: string, answers: Array<Array<string>>) => {
      const currentSessionId = sessionIdRef.current;
      if (!resolved.ok || !currentSessionId) return;
      const connection = { baseUrl: resolved.baseUrl, password };
      await replyToQuestion(connection, currentSessionId, requestId, answers);
      setStreamState((prev) => ({
        ...prev,
        pendingQuestions: prev.pendingQuestions.filter((q) => q.id !== requestId),
      }));
    },
    [password, resolved],
  );

  const dismissQuestion = useCallback(
    async (requestId: string) => {
      const currentSessionId = sessionIdRef.current;
      if (!resolved.ok || !currentSessionId) return;
      const connection = { baseUrl: resolved.baseUrl, password };
      await rejectQuestion(connection, currentSessionId, requestId);
      setStreamState((prev) => ({
        ...prev,
        pendingQuestions: prev.pendingQuestions.filter((q) => q.id !== requestId),
      }));
    },
    [password, resolved],
  );

  const deleteSession = useCallback(
    async (targetSessionId: string) => {
      if (!resolved.ok) {
        throw new Error(resolved.error);
      }
      const connection = { baseUrl: resolved.baseUrl, password };
      const wasActive = targetSessionId === sessionIdRef.current;
      const wasStreaming = isPromptBusy(streamStateRef.current.isStreaming, Boolean(abortControllerRef.current));

      if (wasActive) {
        activeRunIdRef.current += 1;
        abortControllerRef.current?.abort();
        abortControllerRef.current = null;
        rehydratedKeyRef.current = null;
        if (wasStreaming) {
          void abortOpencodeSession(connection, targetSessionId).catch(() => {});
        }
      }

      const outcome = await deleteOpencodeSession(connection, targetSessionId);
      setSessions((prev) => prev.filter((s) => s.id !== targetSessionId));

      if (wasActive) {
        setSessionId(null);
        saveStoredSessionId(null);
        setMessages([]);
        setSavedMessageIds({});
        setStreamState(createInitialStreamState(false));
        setIsPromptInFlight(false);
      }
      return outcome;
    },
    [password, resolved],
  );

  const restoreHiddenSessions = useCallback(async () => {
    clearHiddenSessionIds();
    await refreshSessions();
  }, [refreshSessions]);

  const value: PlaygroundContextValue = {
    connectionStatus,
    connectionError,
    serverVersion,
    resolvedBaseUrl,
    password,
    setPassword,
    models,
    selectedModel: opencodeModel,
    setSelectedModel,
    sessionId,
    sessions,
    sessionsLoading,
    messages,
    savedMessageIds,
    markMessageSaved,
    isStreaming: isPromptBusy(streamState.isStreaming, isPromptInFlight),
    streamingText: streamState.streamingText,
    activeToolStatus: streamState.activeToolStatus,
    activeToolEvents: streamState.toolEvents,
    streamError: streamState.error,
    pendingPermissions: streamState.pendingPermissions,
    pendingQuestions: streamState.pendingQuestions,
    draftMode,
    draftCode,
    draftQuestion,
    setDraftMode,
    setDraftCode,
    setDraftQuestion,
    openSnippetInPlayground,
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
  };

  return <PlaygroundContext.Provider value={value}>{children}</PlaygroundContext.Provider>;
}

// eslint-disable-next-line react-refresh/only-export-components
export function usePlayground(): PlaygroundContextValue {
  const ctx = useContext(PlaygroundContext);
  if (!ctx) throw new Error('usePlayground must be used inside PlaygroundProvider');
  return ctx;
}
