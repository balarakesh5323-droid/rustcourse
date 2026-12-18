import type { OpencodeConnectionMode } from '../types/content.ts';

export const DEFAULT_OPENCODE_BASE_URL = 'http://localhost:4096';
export const OPENCODE_PROXY_PATH = '/api/opencode';

const SESSION_ID_STORAGE_KEY = 'rustvault.opencode.sessionId.v1';
const SERVER_PASSWORD_STORAGE_KEY = 'rustvault.opencode.password.v1';

export type ResolvedOpencodeUrl =
  | { ok: true; baseUrl: string }
  | { ok: false; error: string };

function isViteDev(): boolean {
  return Boolean((import.meta as ImportMeta & { env?: { DEV?: boolean } }).env?.DEV);
}

/**
 * Resolves the effective OpenCode base URL from the selected connection mode
 * and user-configured direct URL, normalizing trailing slashes.
 */
export function resolveOpencodeBaseUrl(
  mode: OpencodeConnectionMode,
  directUrl: string,
  isDev: boolean = isViteDev(),
): ResolvedOpencodeUrl {
  if (mode === 'proxy' || (mode === 'auto' && isDev)) {
    return { ok: true, baseUrl: OPENCODE_PROXY_PATH };
  }

  const trimmed = directUrl.trim();
  if (!trimmed) {
    return { ok: false, error: 'Enter a direct OpenCode server URL (for example http://localhost:4096).' };
  }

  let parsed: URL;
  try {
    parsed = new URL(trimmed);
  } catch {
    return { ok: false, error: `Invalid OpenCode server URL: "${trimmed}". Expected http:// or https:// URL.` };
  }

  if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') {
    return { ok: false, error: `Unsupported URL protocol "${parsed.protocol}". Use http:// or https://.` };
  }

  const normalized = trimmed.replace(/\/+$/, '');
  return { ok: true, baseUrl: normalized };
}

/**
 * Builds an HTTP Basic authorization header for OpenCode server passwords.
 */
export function buildBasicAuthHeader(password: string): string | undefined {
  if (!password.trim()) {
    return undefined;
  }
  const credentials = btoa(`opencode:${password}`);
  return `Basic ${credentials}`;
}

export function loadStoredSessionId(): string | null {
  try {
    if (typeof sessionStorage === 'undefined') return null;
    const raw = sessionStorage.getItem(SESSION_ID_STORAGE_KEY);
    return raw && raw.trim() ? raw.trim() : null;
  } catch {
    return null;
  }
}

export function saveStoredSessionId(sessionId: string | null): void {
  try {
    if (typeof sessionStorage === 'undefined') return;
    if (sessionId && sessionId.trim()) {
      sessionStorage.setItem(SESSION_ID_STORAGE_KEY, sessionId.trim());
    } else {
      sessionStorage.removeItem(SESSION_ID_STORAGE_KEY);
    }
  } catch {
    // Ignore storage errors cleanly
  }
}

export function loadStoredServerPassword(): string {
  try {
    if (typeof sessionStorage === 'undefined') return '';
    return sessionStorage.getItem(SERVER_PASSWORD_STORAGE_KEY) ?? '';
  } catch {
    return '';
  }
}

export function saveStoredServerPassword(password: string): void {
  try {
    if (typeof sessionStorage === 'undefined') return;
    if (password) {
      sessionStorage.setItem(SERVER_PASSWORD_STORAGE_KEY, password);
    } else {
      sessionStorage.removeItem(SERVER_PASSWORD_STORAGE_KEY);
    }
  } catch {
    // Ignore storage errors cleanly
  }
}
