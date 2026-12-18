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
  createInitialStreamState,
  createOpencodeSession,
  fetchOpencodeModels,
  fetchPendingPermissions,
  fetchSessionMessages,
  isPromptBusy,
  mergePendingPermissions,
  reduceStreamEvent,
  replyToPermission,
  sendSessionPrompt,
  subscribeSessionEvents,
  type OpencodeHealthResult,
  type OpencodeModelOption,
  type PendingPermission,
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
  messages: PlaygroundMessage[];
  isStreaming: boolean;
  streamingText: string;
  activeToolStatus: string | null;
  streamError: string | null;
  pendingPermissions: PendingPermission[];
  draftMode: PlaygroundMode;
  draftCode: string;
  draftQuestion: string;
  setDraftMode: (mode: PlaygroundMode) => void;
  setDraftCode: (code: string) => void;
  setDraftQuestion: (question: string) => void;
  openSnippetInPlayground: (input: { code: string; mode?: PlaygroundMode; question?: string }) => void;
  checkConnection: () => Promise<void>;
  sendPrompt: (input: { mode: PlaygroundMode; code: string; question: string }) => Promise<void>;
  cancelActivePrompt: () => void;
  newSession: () => void;
  answerPermission: (requestId: string, reply: 'once' | 'always' | 'reject') => Promise<void>;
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
  const [messages, setMessages] = useState<PlaygroundMessage[]>([]);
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
  const rehydratedSessionRef = useRef<string | null>(null);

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

  const openSnippetInPlayground = useCallback(
    (input: { code: string; mode?: PlaygroundMode; question?: string }) => {
      setDraftMode(input.mode ?? 'explain-syntax');
      setDraftCode(input.code);
      setDraftQuestion(input.question ?? '');
    },
    [],
  );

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
      const loadedModels = await fetchOpencodeModels(connection);
      if (checkRunIdRef.current !== checkId) return;
      setModels(loadedModels);
    } catch {
      if (checkRunIdRef.current !== checkId) return;
      setModels([]);
    }

    const currentSessionId = sessionIdRef.current;
    if (currentSessionId && rehydratedSessionRef.current !== currentSessionId) {
      rehydratedSessionRef.current = currentSessionId;
      try {
        const [history, pending] = await Promise.all([
          fetchSessionMessages(connection, currentSessionId),
          fetchPendingPermissions(connection, currentSessionId),
        ]);
        if (checkRunIdRef.current !== checkId) return;
        setMessages((prev) => (prev.length === 0 ? history : prev));
        if (pending.length > 0) {
          setStreamState((prev) => ({
            ...prev,
            pendingPermissions: mergePendingPermissions(prev.pendingPermissions, pending),
          }));
        }
      } catch {
        if (checkRunIdRef.current !== checkId) return;
        // Session may no longer exist on the server; clear stale local pointer
        rehydratedSessionRef.current = null;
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
    rehydratedSessionRef.current = null;
    setSessionId(null);
    saveStoredSessionId(null);
    setMessages([]);
    setStreamState(createInitialStreamState(false));
    setIsPromptInFlight(false);

    if (wasActive && previousSessionId && resolved.ok) {
      void abortOpencodeSession({ baseUrl: resolved.baseUrl, password }, previousSessionId).catch(() => {});
    }
  }, [password, resolved]);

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
      let permissionPollTimer: number | undefined;
      try {
        if (!activeSessionId) {
          activeSessionId = await createOpencodeSession(connection);
          if (activeRunIdRef.current !== runId) return;
          rehydratedSessionRef.current = activeSessionId;
          setSessionId(activeSessionId);
          saveStoredSessionId(activeSessionId);
        }

        const resolvedSessionId = activeSessionId;
        let resolveTurnSettled!: () => void;
        const settledPromise = new Promise<void>((resolve) => {
          resolveTurnSettled = resolve;
        });

        // Wait briefly for the SSE handshake before firing session.prompt so early events are not missed.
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

        permissionPollTimer = window.setInterval(() => {
          if (activeRunIdRef.current !== runId || controller.signal.aborted) return;
          void fetchPendingPermissions(connection, resolvedSessionId)
            .then((pending) => {
              if (activeRunIdRef.current !== runId || pending.length === 0) return;
              setStreamState((prev) => ({
                ...prev,
                pendingPermissions: mergePendingPermissions(prev.pendingPermissions, pending),
              }));
            })
            .catch(() => {});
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
        if (finalText || turnError) {
          setMessages((prev) => [
            ...prev,
            {
              id: result.messageId ?? makeLocalId('asst'),
              role: 'assistant',
              text: finalText,
              ...(turnError ? { error: turnError } : {}),
              createdAt: new Date().toISOString(),
            },
          ]);
        }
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
            error: message,
            createdAt: new Date().toISOString(),
          },
        ]);
      } finally {
        if (permissionPollTimer !== undefined) {
          window.clearInterval(permissionPollTimer);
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
          }));
        }
      }
    },
    [opencodeModel, password, resolved, sessionId],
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
    messages,
    isStreaming: isPromptBusy(streamState.isStreaming, isPromptInFlight),
    streamingText: streamState.streamingText,
    activeToolStatus: streamState.activeToolStatus,
    streamError: streamState.error,
    pendingPermissions: streamState.pendingPermissions,
    draftMode,
    draftCode,
    draftQuestion,
    setDraftMode,
    setDraftCode,
    setDraftQuestion,
    openSnippetInPlayground,
    checkConnection,
    sendPrompt,
    cancelActivePrompt,
    newSession,
    answerPermission,
  };

  return <PlaygroundContext.Provider value={value}>{children}</PlaygroundContext.Provider>;
}

export function usePlayground(): PlaygroundContextValue {
  const ctx = useContext(PlaygroundContext);
  if (!ctx) throw new Error('usePlayground must be used inside PlaygroundProvider');
  return ctx;
}
