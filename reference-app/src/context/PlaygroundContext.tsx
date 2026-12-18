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
  streamError: string | null;
  pendingPermissions: PendingPermission[];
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

  const streamStateRef = useRef<StreamEventState>(streamState);
  streamStateRef.current = streamState;

  const activeRunIdRef = useRef(0);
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

  const checkConnection = useCallback(async () => {
    if (!enableOpencode) return;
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
      setModels(loadedModels);
    } catch {
      setModels([]);
    }

    if (sessionId && rehydratedSessionRef.current !== sessionId) {
      rehydratedSessionRef.current = sessionId;
      try {
        const [history, pending] = await Promise.all([
          fetchSessionMessages(connection, sessionId),
          fetchPendingPermissions(connection, sessionId),
        ]);
        setMessages((prev) => (prev.length === 0 ? history : prev));
        if (pending.length > 0) {
          setStreamState((prev) => ({ ...prev, pendingPermissions: pending }));
        }
      } catch {
        // Session may no longer exist on the server; clear stale local pointer
        rehydratedSessionRef.current = null;
        setSessionId(null);
        saveStoredSessionId(null);
      }
    }
  }, [enableOpencode, password, resolved, sessionId]);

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

    if (sessionId && resolved.ok) {
      void abortOpencodeSession({ baseUrl: resolved.baseUrl, password }, sessionId).catch(() => {});
    }
  }, [password, resolved, sessionId]);

  const newSession = useCallback(() => {
    activeRunIdRef.current += 1;
    abortControllerRef.current?.abort();
    abortControllerRef.current = null;
    rehydratedSessionRef.current = null;
    setSessionId(null);
    saveStoredSessionId(null);
    setMessages([]);
    setStreamState(createInitialStreamState(false));
  }, []);

  const sendPrompt = useCallback(
    async (input: { mode: PlaygroundMode; code: string; question: string }) => {
      if (!canSubmitPlaygroundInput(input.mode, input.code, input.question)) return;
      if (streamStateRef.current.isStreaming) return;
      if (!resolved.ok) {
        setConnectionStatus('error');
        setConnectionError(resolved.error);
        return;
      }

      const runId = ++activeRunIdRef.current;
      const controller = new AbortController();
      abortControllerRef.current = controller;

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
      try {
        if (!activeSessionId) {
          activeSessionId = await createOpencodeSession(connection, 'RustVault Playground');
          if (activeRunIdRef.current !== runId) return;
          rehydratedSessionRef.current = activeSessionId;
          setSessionId(activeSessionId);
          saveStoredSessionId(activeSessionId);
        }

        const resolvedSessionId = activeSessionId;
        void subscribeSessionEvents(
          connection,
          (event) => {
            if (activeRunIdRef.current !== runId) return;
            setStreamState((prev) => reduceStreamEvent(prev, event, resolvedSessionId));
          },
          controller.signal,
        ).catch(() => {
          // SSE stream closes normally on abort or may be unavailable; prompt response still resolves
        });

        const result = await sendSessionPrompt(connection, {
          sessionID: resolvedSessionId,
          promptText,
          modelKey: opencodeModel || undefined,
          signal: controller.signal,
        });

        if (activeRunIdRef.current !== runId) return;
        setConnectionStatus('connected');
        setConnectionError(null);

        const finalText = result.text.trim() || streamStateRef.current.streamingText.trim();
        if (finalText) {
          setMessages((prev) => [
            ...prev,
            {
              id: result.messageId ?? makeLocalId('asst'),
              role: 'assistant',
              text: finalText,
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
        if (activeRunIdRef.current === runId) {
          controller.abort();
          if (abortControllerRef.current === controller) {
            abortControllerRef.current = null;
          }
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
      if (!resolved.ok) return;
      const connection = { baseUrl: resolved.baseUrl, password };
      await replyToPermission(connection, requestId, reply);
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
    isStreaming: streamState.isStreaming,
    streamingText: streamState.streamingText,
    streamError: streamState.error,
    pendingPermissions: streamState.pendingPermissions,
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
