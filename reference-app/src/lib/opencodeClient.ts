import {
  createOpencodeClient,
  type OpencodeClient,
  type Part,
  type PermissionV2Request,
  type QuestionV2Info,
  type QuestionV2Request,
  type SessionMessage,
} from '@opencode-ai/sdk/v2/client';
import { buildBasicAuthHeader } from './opencodeConfig.ts';
import type { PlaygroundMode } from './opencodePrompts.ts';

export interface OpencodeClientConnection {
  baseUrl: string;
  password?: string;
}

export interface OpencodeModelOption {
  id: string; // "<providerID>/<modelID>"
  providerID: string;
  modelID: string;
  label: string;
  isDefault?: boolean;
}

export interface OpencodeHealthResult {
  status: 'connected' | 'unreachable' | 'auth_required' | 'error';
  version?: string;
  error?: string;
}

export interface PendingPermission {
  id: string;
  sessionID: string;
  permission: string;
  patterns: string[];
  metadata: Record<string, unknown>;
  always: string[];
}

export interface PendingQuestion {
  id: string;
  sessionID: string;
  questions: QuestionV2Info[];
}

export interface OpencodeSessionSummary {
  id: string;
  createdAt: string;
  updatedAt: string;
  agent?: string;
  modelLabel?: string;
}

export interface PlaygroundMessage {
  id: string;
  role: 'user' | 'assistant';
  text: string;
  mode?: PlaygroundMode;
  code?: string;
  question?: string;
  toolsUsed?: string[];
  createdAt: string;
  error?: string;
}

export interface StreamEventState {
  isStreaming: boolean;
  streamingText: string;
  partsById: Record<string, string>;
  partOrder: string[];
  userMessageIds: Record<string, true>;
  pendingPermissions: PendingPermission[];
  pendingQuestions: PendingQuestion[];
  activeToolStatus: string | null;
  toolEvents: string[];
  error: string | null;
}

export function isPromptBusy(isStreaming: boolean, hasActiveRequest: boolean): boolean {
  return isStreaming || hasActiveRequest;
}

export function mergePendingPermissions(
  existing: PendingPermission[],
  polled: PendingPermission[],
): PendingPermission[] {
  if (polled.length === 0) return existing;
  const seen = new Set(existing.map((item) => item.id));
  const additions = polled.filter((item) => !seen.has(item.id));
  return additions.length > 0 ? [...existing, ...additions] : existing;
}

export function mergePendingQuestions(
  existing: PendingQuestion[],
  polled: PendingQuestion[],
): PendingQuestion[] {
  if (polled.length === 0) return existing;
  const seen = new Set(existing.map((item) => item.id));
  const additions = polled.filter((item) => !seen.has(item.id));
  return additions.length > 0 ? [...existing, ...additions] : existing;
}

function appendToolEvent(existing: string[], entry: string): string[] {
  if (!entry) return existing;
  if (existing[existing.length - 1] === entry) return existing;
  return [...existing, entry];
}
export function formatPermissionMetadata(
  metadata: Record<string, unknown>,
): Array<{ key: string; value: string }> {
  const entries: Array<{ key: string; value: string }> = [];
  for (const [key, raw] of Object.entries(metadata)) {
    if (typeof raw === 'string') {
      const trimmed = raw.trim();
      if (trimmed) {
        entries.push({ key, value: trimmed.length > 240 ? `${trimmed.slice(0, 237)}...` : trimmed });
      }
    } else if (typeof raw === 'number' || typeof raw === 'boolean') {
      entries.push({ key, value: String(raw) });
    }
  }
  return entries;
}

export function createInitialStreamState(isStreaming = false): StreamEventState {
  return {
    isStreaming,
    streamingText: '',
    partsById: {},
    partOrder: [],
    userMessageIds: {},
    pendingPermissions: [],
    pendingQuestions: [],
    activeToolStatus: null,
    toolEvents: [],
    error: null,
  };
}

function rebuildStreamingText(partOrder: string[], partsById: Record<string, string>): string {
  return partOrder.map((id) => partsById[id] ?? '').join('');
}

function extractEventError(rawError: unknown): string {
  if (!rawError) return 'OpenCode session returned an error.';
  if (typeof rawError === 'string') return rawError;
  if (typeof rawError === 'object') {
    const record = rawError as Record<string, unknown>;
    if (typeof record.message === 'string' && record.message.trim()) return record.message;
    const data = record.data as Record<string, unknown> | undefined;
    if (data && typeof data.message === 'string' && data.message.trim()) return data.message;
    if (typeof record.name === 'string') return record.name;
  }
  return 'OpenCode session returned an error.';
}

function extractAssistantError(info: unknown): string | undefined {
  if (!info || typeof info !== 'object') return undefined;
  const record = info as { error?: unknown };
  if (!record.error) return undefined;
  return extractEventError(record.error);
}

function formatToolInputSummary(toolName: string, input: unknown): string {
  if (!input || typeof input !== 'object') {
    return `Running ${toolName}...`;
  }
  const rec = input as Record<string, unknown>;
  const detail =
    (typeof rec.filePath === 'string' && rec.filePath) ||
    (typeof rec.path === 'string' && rec.path) ||
    (typeof rec.command === 'string' && rec.command) ||
    (typeof rec.pattern === 'string' && rec.pattern) ||
    (typeof rec.query === 'string' && rec.query) ||
    '';
  if (!detail) return `Running ${toolName}...`;
  const compact = detail.length > 80 ? `${detail.slice(0, 77)}...` : detail;
  return `Running ${toolName}: ${compact}`;
}

function unwrapEvent(rawEvent: unknown): { type: string; props: Record<string, unknown> } | null {
  if (!rawEvent || typeof rawEvent !== 'object') return null;
  const rawRecord = rawEvent as Record<string, unknown>;

  let eventObj: Record<string, unknown> | null = null;
  if (typeof rawRecord.type === 'string') {
    eventObj = rawRecord;
  } else if (
    rawRecord.data &&
    typeof rawRecord.data === 'object' &&
    typeof (rawRecord.data as { type?: unknown }).type === 'string'
  ) {
    eventObj = rawRecord.data as Record<string, unknown>;
  }

  if (!eventObj || typeof eventObj.type !== 'string') return null;

  const props =
    eventObj.data && typeof eventObj.data === 'object'
      ? (eventObj.data as Record<string, unknown>)
      : eventObj.properties && typeof eventObj.properties === 'object'
        ? (eventObj.properties as Record<string, unknown>)
        : {};

  return { type: eventObj.type, props };
}

/**
 * Pure reducer applying an OpenCode SSE event onto the active session's stream state.
 * Supports both v2 durable session events (`event.data`) and v1 `event.properties`.
 * Events belonging to other sessions are ignored.
 */
export function reduceStreamEvent(
  state: StreamEventState,
  rawEvent: unknown,
  activeSessionId: string,
): StreamEventState {
  const unwrapped = unwrapEvent(rawEvent);
  if (!unwrapped) return state;

  const { type, props } = unwrapped;
  const eventSessionId = typeof props.sessionID === 'string' ? props.sessionID : undefined;
  if (eventSessionId && eventSessionId !== activeSessionId) {
    return state;
  }

  switch (type) {
    case 'message.updated': {
      const info = props.info as { id?: unknown; role?: unknown } | undefined;
      if (info && typeof info.id === 'string' && info.role === 'user') {
        if (state.userMessageIds[info.id]) return state;
        return {
          ...state,
          userMessageIds: { ...state.userMessageIds, [info.id]: true },
        };
      }
      return state;
    }

    case 'message.part.updated': {
      const part = props.part as Partial<Part> & {
        id?: string;
        sessionID?: string;
        messageID?: string;
        type?: string;
        text?: string;
        synthetic?: boolean;
        ignored?: boolean;
      };
      if (!part || part.type !== 'text' || typeof part.id !== 'string') {
        return state;
      }
      if (part.sessionID && part.sessionID !== activeSessionId) {
        return state;
      }
      if ((part.messageID && state.userMessageIds[part.messageID]) || part.synthetic || part.ignored) {
        return state;
      }

      const partOrder = state.partOrder.includes(part.id) ? state.partOrder : [...state.partOrder, part.id];
      const partsById = { ...state.partsById, [part.id]: part.text ?? '' };
      return {
        ...state,
        isStreaming: true,
        activeToolStatus: null,
        partOrder,
        partsById,
        streamingText: rebuildStreamingText(partOrder, partsById),
      };
    }

    case 'message.part.delta': {
      const messageID = typeof props.messageID === 'string' ? props.messageID : undefined;
      const partID = typeof props.partID === 'string' ? props.partID : undefined;
      const field = typeof props.field === 'string' ? props.field : undefined;
      const delta = typeof props.delta === 'string' ? props.delta : undefined;
      if (!partID || field !== 'text' || delta === undefined) {
        return state;
      }
      if (messageID && state.userMessageIds[messageID]) {
        return state;
      }

      const partOrder = state.partOrder.includes(partID) ? state.partOrder : [...state.partOrder, partID];
      const partsById = { ...state.partsById, [partID]: (state.partsById[partID] ?? '') + delta };
      return {
        ...state,
        isStreaming: true,
        activeToolStatus: null,
        partOrder,
        partsById,
        streamingText: rebuildStreamingText(partOrder, partsById),
      };
    }

    case 'session.next.text.delta': {
      const textID = typeof props.textID === 'string' ? props.textID : undefined;
      const delta = typeof props.delta === 'string' ? props.delta : undefined;
      if (!textID || delta === undefined) {
        return state;
      }
      const partOrder = state.partOrder.includes(textID) ? state.partOrder : [...state.partOrder, textID];
      const partsById = { ...state.partsById, [textID]: (state.partsById[textID] ?? '') + delta };
      return {
        ...state,
        isStreaming: true,
        activeToolStatus: null,
        partOrder,
        partsById,
        streamingText: rebuildStreamingText(partOrder, partsById),
      };
    }

    case 'session.next.text.ended': {
      const textID = typeof props.textID === 'string' ? props.textID : undefined;
      const text = typeof props.text === 'string' ? props.text : undefined;
      if (!textID || text === undefined) {
        return state;
      }
      const partOrder = state.partOrder.includes(textID) ? state.partOrder : [...state.partOrder, textID];
      const partsById = { ...state.partsById, [textID]: text };
      return {
        ...state,
        activeToolStatus: null,
        partOrder,
        partsById,
        streamingText: rebuildStreamingText(partOrder, partsById),
      };
    }

    case 'session.next.tool.input.started': {
      const name = typeof props.name === 'string' ? props.name : 'tool';
      return {
        ...state,
        isStreaming: true,
        activeToolStatus: `Preparing ${name}...`,
      };
    }

    case 'session.next.tool.called': {
      const tool = typeof props.tool === 'string' ? props.tool : 'tool';
      const summary = formatToolInputSummary(tool, props.input);
      return {
        ...state,
        isStreaming: true,
        activeToolStatus: summary,
        toolEvents: appendToolEvent(state.toolEvents, summary),
      };
    }

    case 'session.next.shell.started': {
      const command = typeof props.command === 'string' ? props.command : 'shell command';
      const compact = command.length > 80 ? `${command.slice(0, 77)}...` : command;
      const summary = `Running shell: ${compact}`;
      return {
        ...state,
        isStreaming: true,
        activeToolStatus: summary,
        toolEvents: appendToolEvent(state.toolEvents, summary),
      };
    }

    case 'session.next.shell.ended':
      return {
        ...state,
        activeToolStatus: null,
      };

    case 'permission.asked':
    case 'permission.v2.asked': {
      const id = typeof props.id === 'string' ? props.id : undefined;
      const permission =
        typeof props.action === 'string'
          ? props.action
          : typeof props.permission === 'string'
            ? props.permission
            : 'tool';
      if (!id) return state;
      if (state.pendingPermissions.some((item) => item.id === id)) {
        return state;
      }
      const rawPatterns = Array.isArray(props.resources)
        ? props.resources
        : Array.isArray(props.patterns)
          ? props.patterns
          : [];
      const rawAlways = Array.isArray(props.save)
        ? props.save
        : Array.isArray(props.always)
          ? props.always
          : [];
      const nextPermission: PendingPermission = {
        id,
        sessionID: eventSessionId ?? activeSessionId,
        permission,
        patterns: rawPatterns.filter((p): p is string => typeof p === 'string'),
        metadata:
          props.metadata && typeof props.metadata === 'object' ? (props.metadata as Record<string, unknown>) : {},
        always: rawAlways.filter((p): p is string => typeof p === 'string'),
      };
      return {
        ...state,
        pendingPermissions: [...state.pendingPermissions, nextPermission],
      };
    }

    case 'permission.replied':
    case 'permission.v2.replied': {
      const requestID = typeof props.requestID === 'string' ? props.requestID : undefined;
      if (!requestID) return state;
      return {
        ...state,
        pendingPermissions: state.pendingPermissions.filter((item) => item.id !== requestID),
      };
    }

    case 'question.asked':
    case 'question.v2.asked': {
      const id = typeof props.id === 'string' ? props.id : undefined;
      const rawQuestions = Array.isArray(props.questions) ? (props.questions as QuestionV2Info[]) : [];
      if (!id || rawQuestions.length === 0) return state;
      if (state.pendingQuestions.some((item) => item.id === id)) return state;
      return {
        ...state,
        pendingQuestions: [
          ...state.pendingQuestions,
          {
            id,
            sessionID: eventSessionId ?? activeSessionId,
            questions: rawQuestions,
          },
        ],
      };
    }

    case 'question.replied':
    case 'question.v2.replied':
    case 'question.rejected':
    case 'question.v2.rejected': {
      const requestID = typeof props.requestID === 'string' ? props.requestID : undefined;
      if (!requestID) return state;
      return {
        ...state,
        pendingQuestions: state.pendingQuestions.filter((item) => item.id !== requestID),
      };
    }

    case 'session.next.step.ended': {
      const finish = typeof props.finish === 'string' ? props.finish : undefined;
      if (finish && finish !== 'tool-calls') {
        return {
          ...state,
          isStreaming: false,
          activeToolStatus: null,
        };
      }
      return state;
    }

    case 'session.idle':
      return {
        ...state,
        isStreaming: false,
        activeToolStatus: null,
      };

    case 'session.error':
    case 'session.next.step.failed':
      return {
        ...state,
        isStreaming: false,
        activeToolStatus: null,
        error: extractEventError(props.error),
      };

    default:
      return state;
  }
}

export function createConfiguredClient(connection: OpencodeClientConnection): OpencodeClient {
  const authHeader = buildBasicAuthHeader(connection.password ?? '');
  return createOpencodeClient({
    baseUrl: connection.baseUrl,
    cache: 'no-store',
    ...(authHeader ? { headers: { Authorization: authHeader } } : {}),
  });
}

function formatSdkError(error: unknown, status?: number): string {
  if (status === 401 || status === 403) {
    return 'Authentication required. Enter your OpenCode server password.';
  }
  if (error instanceof Error) {
    return error.message;
  }
  if (error && typeof error === 'object' && 'message' in error && typeof error.message === 'string') {
    return error.message;
  }
  return 'Unable to reach OpenCode server.';
}

export async function checkOpencodeHealth(connection: OpencodeClientConnection): Promise<OpencodeHealthResult> {
  try {
    const client = createConfiguredClient(connection);
    const result = await client.v2.location.get();
    if (result.response?.status === 401 || result.response?.status === 403) {
      return { status: 'auth_required', error: 'OpenCode server requires a password (HTTP 401).' };
    }
    if (result.error || !result.data) {
      return { status: 'error', error: formatSdkError(result.error, result.response?.status) };
    }
    return { status: 'connected' };
  } catch (err) {
    return {
      status: 'unreachable',
      error: err instanceof Error ? err.message : 'Unable to reach OpenCode server.',
    };
  }
}

export async function fetchOpencodeModels(connection: OpencodeClientConnection): Promise<OpencodeModelOption[]> {
  const client = createConfiguredClient(connection);
  const [modelsRes, providersRes] = await Promise.all([client.v2.model.list(), client.v2.provider.list()]);
  if (modelsRes.error || !modelsRes.data) {
    throw new Error(formatSdkError(modelsRes.error, modelsRes.response?.status));
  }

  const providerNameById = new Map<string, string>();
  for (const p of providersRes.data?.data ?? []) {
    providerNameById.set(p.id, p.name || p.id);
  }

  const options: OpencodeModelOption[] = modelsRes.data.data.map((model) => {
    const providerName = providerNameById.get(model.providerID) ?? model.providerID;
    return {
      id: `${model.providerID}/${model.id}`,
      providerID: model.providerID,
      modelID: model.id,
      label: `${providerName}: ${model.name || model.id}`,
    };
  });

  options.sort((a, b) => a.label.localeCompare(b.label));
  return options;
}

export async function createOpencodeSession(connection: OpencodeClientConnection): Promise<string> {
  const client = createConfiguredClient(connection);
  // SDK v2 buildClientParams omits `body` when all body keys are undefined; pass `{ body: {} }` so POST /api/session receives `{}`.
  const result = await client.v2.session.create(
    {},
    { body: {} } as { throwOnError?: false },
  );
  if (result.error || !result.data?.data) {
    throw new Error(formatSdkError(result.error, result.response?.status));
  }
  return result.data.data.id;
}

const HIDDEN_SESSIONS_KEY = 'rustvault.opencode.hiddenSessions.v1';
const hiddenSessionIds = new Set<string>();

function loadHiddenSessionIds(): Set<string> {
  try {
    if (typeof localStorage === 'undefined') return hiddenSessionIds;
    const raw = localStorage.getItem(HIDDEN_SESSIONS_KEY);
    if (!raw) return hiddenSessionIds;
    const parsed = JSON.parse(raw);
    if (Array.isArray(parsed)) {
      for (const item of parsed) {
        if (typeof item === 'string') hiddenSessionIds.add(item);
      }
    }
  } catch {
    // Ignore storage errors cleanly
  }
  return hiddenSessionIds;
}

function addHiddenSessionId(sessionID: string): void {
  hiddenSessionIds.add(sessionID);
  try {
    if (typeof localStorage === 'undefined') return;
    localStorage.setItem(HIDDEN_SESSIONS_KEY, JSON.stringify([...hiddenSessionIds]));
  } catch {
    // Ignore storage errors cleanly
  }
}

export function clearHiddenSessionIds(): void {
  hiddenSessionIds.clear();
  try {
    if (typeof localStorage === 'undefined') return;
    localStorage.removeItem(HIDDEN_SESSIONS_KEY);
  } catch {
    // Ignore storage errors cleanly
  }
}

export async function deleteOpencodeSession(
  connection: OpencodeClientConnection,
  sessionID: string,
): Promise<{ deletedOnServer: boolean; hiddenLocally: boolean }> {
  const authHeader = buildBasicAuthHeader(connection.password ?? '');
  const headers = new Headers();
  if (authHeader) {
    headers.set('Authorization', authHeader);
  }

  const response = await fetch(`${connection.baseUrl}/api/session/${encodeURIComponent(sessionID)}`, {
    method: 'DELETE',
    cache: 'no-store',
    headers,
  });

  if (response.ok) {
    return { deletedOnServer: true, hiddenLocally: false };
  }
  if (response.status === 404 || response.status === 405) {
    addHiddenSessionId(sessionID);
    return { deletedOnServer: false, hiddenLocally: true };
  }
  throw new Error(formatSdkError(new Error(`Failed to delete session (HTTP ${response.status}).`), response.status));
}

export async function fetchOpencodeSessions(
  connection: OpencodeClientConnection,
  limit = 20,
): Promise<OpencodeSessionSummary[]> {
  const client = createConfiguredClient(connection);
  const result = await client.v2.session.list({ limit, order: 'desc' });
  if (result.error || !result.data?.data) {
    throw new Error(formatSdkError(result.error, result.response?.status));
  }

  const hidden = loadHiddenSessionIds();
  return [...result.data.data]
    .filter((s) => !hidden.has(s.id))
    .sort((a, b) => (b.time?.updated ?? b.time?.created ?? 0) - (a.time?.updated ?? a.time?.created ?? 0))
    .map((s) => ({
      id: s.id,
      createdAt: s.time?.created ? new Date(s.time.created).toISOString() : new Date().toISOString(),
      updatedAt: s.time?.updated ? new Date(s.time.updated).toISOString() : new Date().toISOString(),
      ...(s.agent ? { agent: s.agent } : {}),
      ...(s.model ? { modelLabel: `${s.model.providerID}/${s.model.id}` } : {}),
    }));
}

function mapV2Message(entry: SessionMessage): PlaygroundMessage | null {
  const createdAtMs = entry.time?.created;
  const createdAt = createdAtMs ? new Date(createdAtMs).toISOString() : new Date().toISOString();

  if (entry.type === 'user') {
    const text = entry.text.trim();
    if (!text) return null;
    return {
      id: entry.id,
      role: 'user',
      text,
      createdAt,
    };
  }

  if (entry.type === 'assistant') {
    const text = entry.content
      .filter((part): part is Extract<typeof part, { type: 'text' }> => part.type === 'text')
      .map((part) => part.text)
      .join('\n')
      .trim();
    const toolsUsed = entry.content
      .filter((part): part is Extract<typeof part, { type: 'tool' }> => part.type === 'tool')
      .map((part) => part.name);
    const error = extractAssistantError(entry);
    if (!text && !error) return null;
    return {
      id: entry.id,
      role: 'assistant',
      text,
      ...(toolsUsed.length > 0 ? { toolsUsed } : {}),
      ...(error ? { error } : {}),
      createdAt,
    };
  }

  return null;
}

export async function fetchSessionMessages(
  connection: OpencodeClientConnection,
  sessionID: string,
): Promise<PlaygroundMessage[]> {
  const client = createConfiguredClient(connection);
  const result = await client.v2.session.messages({ sessionID });
  if (result.error || !result.data?.data) {
    throw new Error(formatSdkError(result.error, result.response?.status));
  }

  return result.data.data.map(mapV2Message).filter((msg): msg is PlaygroundMessage => msg !== null);
}

export function parseModelSelection(modelKey: string): { providerID: string; modelID: string } | undefined {
  const trimmed = modelKey.trim();
  if (!trimmed) return undefined;
  const slashIndex = trimmed.indexOf('/');
  if (slashIndex <= 0 || slashIndex >= trimmed.length - 1) return undefined;
  return {
    providerID: trimmed.slice(0, slashIndex),
    modelID: trimmed.slice(slashIndex + 1),
  };
}

function sleepWithAbort(ms: number, signal?: AbortSignal): Promise<void> {
  if (signal?.aborted) return Promise.resolve();
  return new Promise((resolve) => {
    const timer = setTimeout(() => {
      signal?.removeEventListener('abort', onAbort);
      resolve();
    }, ms);
    const onAbort = () => {
      clearTimeout(timer);
      resolve();
    };
    signal?.addEventListener('abort', onAbort, { once: true });
  });
}

function isAssistantMessageComplete(entry: SessionMessage): boolean {
  if (entry.type !== 'assistant') return false;
  if (entry.time?.completed !== undefined) return true;
  if (entry.error !== undefined) return true;
  if (entry.finish && entry.finish !== 'tool-calls') return true;
  return false;
}

async function waitForMessagesCompletion(
  client: OpencodeClient,
  sessionID: string,
  previousAssistantIds: Set<string>,
  signal?: AbortSignal,
  pollIntervalMs = 1500,
  settledPromise?: Promise<void>,
): Promise<void> {
  const maxWaitMs = 180_000;
  const startedAt = Date.now();
  let settled = false;
  let settledWatcher: Promise<void> | undefined;
  if (settledPromise) {
    settledWatcher = settledPromise.then(() => {
      settled = true;
    });
  }

  while (!signal?.aborted && Date.now() - startedAt < maxWaitMs) {
    const msgRes = await client.v2.session.messages({ sessionID }, signal ? { signal } : undefined);
    if (!msgRes.error && msgRes.data?.data) {
      const assistantMessages = msgRes.data.data.filter(
        (m): m is Extract<SessionMessage, { type: 'assistant' }> => m.type === 'assistant',
      );
      const latestNewAssistant = [...assistantMessages]
        .reverse()
        .find((m) => !previousAssistantIds.has(m.id));
      if (latestNewAssistant && isAssistantMessageComplete(latestNewAssistant)) {
        return;
      }

      if (settled && latestNewAssistant) {
        return;
      }

      if (latestNewAssistant) {
        try {
          const activeRes = await client.v2.session.active(signal ? { signal } : undefined);
          if (!activeRes.error && activeRes.data && activeRes.data.data) {
            const activeData = activeRes.data.data as unknown;
            const stillActive = Array.isArray(activeData)
              ? activeData.some((s) => typeof s === 'object' && s !== null && (s as { id?: string }).id === sessionID)
              : typeof activeData === 'object' && activeData !== null && sessionID in activeData;
            if (!stillActive) {
              return;
            }
          }
        } catch {
          // Optional active check; keep polling messages
        }
      }
    }

    if (settled) {
      // Give the server a brief moment to flush the final projected message after SSE idle, then re-read once
      await sleepWithAbort(Math.min(100, pollIntervalMs), signal);
      return;
    }

    if (settledWatcher) {
      await Promise.race([settledWatcher, sleepWithAbort(pollIntervalMs, signal)]);
    } else {
      await sleepWithAbort(pollIntervalMs, signal);
    }
  }
}

export async function sendSessionPrompt(
  connection: OpencodeClientConnection,
  params: {
    sessionID: string;
    promptText: string;
    modelKey?: string;
    signal?: AbortSignal;
    pollIntervalMs?: number;
    settledPromise?: Promise<void>;
  },
): Promise<{ text: string; messageId?: string; toolsUsed?: string[]; error?: string }> {
  const client = createConfiguredClient(connection);
  const reqOpts = params.signal ? { signal: params.signal } : undefined;

  const previousAssistantIds = new Set<string>();
  try {
    const prevRes = await client.v2.session.messages({ sessionID: params.sessionID }, reqOpts);
    for (const msg of prevRes.data?.data ?? []) {
      if (msg.type === 'assistant') {
        previousAssistantIds.add(msg.id);
      }
    }
  } catch {
    // Proceed even if initial history read fails
  }

  const model = params.modelKey ? parseModelSelection(params.modelKey) : undefined;
  if (model) {
    const switchRes = await client.v2.session.switchModel(
      {
        sessionID: params.sessionID,
        model: { providerID: model.providerID, id: model.modelID },
      },
      reqOpts,
    );
    if (switchRes.error) {
      throw new Error(formatSdkError(switchRes.error, switchRes.response?.status));
    }
  }

  // This OpenCode server expects flat `{ text }` at POST /api/session/{id}/prompt; fall back to `{ prompt: { text } }` if a server expects nested `prompt`.
  let promptRes = await client.v2.session.prompt(
    { sessionID: params.sessionID },
    { ...(reqOpts ?? {}), body: { text: params.promptText } } as { throwOnError?: false; signal?: AbortSignal },
  );
  if (
    promptRes.error &&
    promptRes.response?.status === 400 &&
    formatSdkError(promptRes.error, 400).toLowerCase().includes('prompt')
  ) {
    promptRes = await client.v2.session.prompt(
      {
        sessionID: params.sessionID,
        prompt: { text: params.promptText },
      },
      reqOpts,
    );
  }
  if (promptRes.error || !promptRes.data) {
    throw new Error(formatSdkError(promptRes.error, promptRes.response?.status));
  }

  await waitForMessagesCompletion(
    client,
    params.sessionID,
    previousAssistantIds,
    params.signal,
    params.pollIntervalMs,
    params.settledPromise,
  );

  const history = await fetchSessionMessages(connection, params.sessionID);
  const lastAssistant = [...history].reverse().find((msg) => msg.role === 'assistant');
  return {
    text: lastAssistant?.text ?? '',
    messageId: lastAssistant?.id,
    ...(lastAssistant?.toolsUsed ? { toolsUsed: lastAssistant.toolsUsed } : {}),
    ...(lastAssistant?.error ? { error: lastAssistant.error } : {}),
  };
}

export async function abortOpencodeSession(connection: OpencodeClientConnection, sessionID: string): Promise<void> {
  const client = createConfiguredClient(connection);
  await client.v2.session.interrupt({ sessionID });
}

export async function fetchPendingPermissions(
  connection: OpencodeClientConnection,
  sessionID: string,
): Promise<PendingPermission[]> {
  const client = createConfiguredClient(connection);
  const result = await client.v2.session.permission.list({ sessionID });
  if (result.error || !result.data?.data) {
    return [];
  }
  return result.data.data.map((item: PermissionV2Request) => ({
    id: item.id,
    sessionID: item.sessionID,
    permission: item.action,
    patterns: item.resources,
    metadata: item.metadata ?? {},
    always: item.save ?? [],
  }));
}

export async function replyToPermission(
  connection: OpencodeClientConnection,
  sessionID: string,
  requestID: string,
  reply: 'once' | 'always' | 'reject',
): Promise<void> {
  const client = createConfiguredClient(connection);
  const result = await client.v2.session.permission.reply({ sessionID, requestID, reply });
  if (result.error) {
    throw new Error(formatSdkError(result.error, result.response?.status));
  }
}

const UNSUPPORTED_QUESTION_KEY = 'rustvault.opencode.unsupportedQuestionUrls.v1';
const unsupportedQuestionUrls = new Set<string>();

function loadUnsupportedQuestionUrls(): Set<string> {
  try {
    if (typeof localStorage === 'undefined') return unsupportedQuestionUrls;
    const raw = localStorage.getItem(UNSUPPORTED_QUESTION_KEY);
    if (!raw) return unsupportedQuestionUrls;
    const parsed = JSON.parse(raw);
    if (Array.isArray(parsed)) {
      for (const item of parsed) {
        if (typeof item === 'string') unsupportedQuestionUrls.add(item);
      }
    }
  } catch {
    // Ignore storage errors cleanly
  }
  return unsupportedQuestionUrls;
}

function markQuestionUrlUnsupported(baseUrl: string): void {
  unsupportedQuestionUrls.add(baseUrl);
  try {
    if (typeof localStorage === 'undefined') return;
    localStorage.setItem(UNSUPPORTED_QUESTION_KEY, JSON.stringify([...unsupportedQuestionUrls]));
  } catch {
    // Ignore storage errors cleanly
  }
}

export async function fetchPendingQuestions(
  connection: OpencodeClientConnection,
  sessionID: string,
): Promise<PendingQuestion[]> {
  if (loadUnsupportedQuestionUrls().has(connection.baseUrl)) {
    return [];
  }
  const client = createConfiguredClient(connection);
  const result = await client.v2.session.question.list({ sessionID });
  if (result.response?.status === 404) {
    markQuestionUrlUnsupported(connection.baseUrl);
    return [];
  }
  if (result.error || !result.data?.data) {
    return [];
  }
  return result.data.data.map((item: QuestionV2Request) => ({
    id: item.id,
    sessionID: item.sessionID,
    questions: item.questions,
  }));
}

export async function replyToQuestion(
  connection: OpencodeClientConnection,
  sessionID: string,
  requestID: string,
  answers: Array<Array<string>>,
): Promise<void> {
  const client = createConfiguredClient(connection);
  const result = await client.v2.session.question.reply({
    sessionID,
    requestID,
    questionV2Reply: { answers },
  });
  if (result.error) {
    throw new Error(formatSdkError(result.error, result.response?.status));
  }
}

export async function rejectQuestion(
  connection: OpencodeClientConnection,
  sessionID: string,
  requestID: string,
): Promise<void> {
  const client = createConfiguredClient(connection);
  const result = await client.v2.session.question.reject({ sessionID, requestID });
  if (result.error) {
    throw new Error(formatSdkError(result.error, result.response?.status));
  }
}

export async function subscribeSessionEvents(
  connection: OpencodeClientConnection,
  _sessionID: string,
  onEvent: (event: unknown) => void,
  signal: AbortSignal,
  onReady?: () => void,
): Promise<void> {
  const client = createConfiguredClient(connection);
  // Connect directly to `/api/event` (which works across OpenCode v2 servers without a per-session 404 probe).
  const globalSub = await client.v2.event.subscribe({
    signal,
    sseMaxRetryAttempts: 1,
  });
  onReady?.();

  for await (const event of globalSub.stream) {
    if (signal.aborted) break;
    onEvent(event);
  }
}
