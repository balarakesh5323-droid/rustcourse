import assert from 'node:assert/strict';
import test from 'node:test';
import { buildBasicAuthHeader, resolveOpencodeBaseUrl } from '../src/lib/opencodeConfig.ts';
import { loadPkmState } from '../src/lib/storage.ts';

test('resolveOpencodeBaseUrl resolves auto, proxy, and normalizes direct URLs', () => {
  assert.deepEqual(resolveOpencodeBaseUrl('auto', 'http://localhost:4096', true), {
    ok: true,
    baseUrl: '/api/opencode',
  });
  assert.deepEqual(resolveOpencodeBaseUrl('auto', '  http://localhost:4096/// ', false), {
    ok: true,
    baseUrl: 'http://localhost:4096',
  });
  assert.deepEqual(resolveOpencodeBaseUrl('proxy', 'http://localhost:4096', false), {
    ok: true,
    baseUrl: '/api/opencode',
  });
  assert.deepEqual(resolveOpencodeBaseUrl('direct', 'http://127.0.0.1:4096/', true), {
    ok: true,
    baseUrl: 'http://127.0.0.1:4096',
  });

  const invalid = resolveOpencodeBaseUrl('direct', 'not-a-url', true);
  assert.equal(invalid.ok, false);

  const blank = resolveOpencodeBaseUrl('direct', '   ', true);
  assert.equal(blank.ok, false);
});

test('buildBasicAuthHeader encodes opencode:<password> only when non-empty', () => {
  assert.equal(buildBasicAuthHeader(''), undefined);
  assert.equal(buildBasicAuthHeader('   '), undefined);
  assert.equal(buildBasicAuthHeader('secret'), `Basic ${btoa('opencode:secret')}`);
});

test('loadPkmState migrates legacy storage missing OpenCode fields', () => {
  const store = new Map([
    [
      'rustvault.pkm.v1',
      JSON.stringify({
        bookmarks: ['ownership'],
        preferences: { theme: 'light' },
      }),
    ],
  ]);

  const previousStorage = globalThis.localStorage;
  Object.defineProperty(globalThis, 'localStorage', {
    configurable: true,
    value: {
      getItem: (key) => store.get(key) ?? null,
      setItem: (key, val) => store.set(key, String(val)),
    },
  });

  try {
    const state = loadPkmState();
    assert.deepEqual(state.bookmarks, ['ownership']);
    assert.equal(state.preferences.theme, 'light');
    assert.equal(state.preferences.enableOpencode, true);
    assert.equal(state.preferences.opencodeConnectionMode, 'auto');
    assert.equal(state.preferences.opencodeBaseUrl, 'http://localhost:4096');
    assert.equal(state.preferences.opencodeModel, '');
  } finally {
    if (previousStorage === undefined) {
      delete globalThis.localStorage;
    } else {
      Object.defineProperty(globalThis, 'localStorage', {
        configurable: true,
        value: previousStorage,
      });
    }
  }
});

import {
  buildPlaygroundPrompt,
  canSubmitPlaygroundInput,
} from '../src/lib/opencodePrompts.ts';
import {
  createInitialStreamState,
  reduceStreamEvent,
} from '../src/lib/opencodeClient.ts';

test('canSubmitPlaygroundInput rejects blank code + blank question', () => {
  assert.equal(canSubmitPlaygroundInput('explain-syntax', '   \n ', '  '), false);
  assert.equal(canSubmitPlaygroundInput('freeform', '', '   '), false);
  assert.equal(canSubmitPlaygroundInput('explain-syntax', 'fn main() {}', ''), true);
  assert.equal(canSubmitPlaygroundInput('freeform', '', 'What is Deref coercion?'), true);
});

test('buildPlaygroundPrompt formats preset instructions, fenced rust block, and question', () => {
  const prompt = buildPlaygroundPrompt({
    mode: 'explain-method',
    code: 'v.iter().map(|x| x + 1)',
    question: 'Why does this need collect?',
  });

  assert.match(prompt, /method/i);
  assert.match(prompt, /```rust\nv\.iter\(\)\.map\(\|x\| x \+ 1\)\n```/);
  assert.match(prompt, /Why does this need collect\?/);
});

test('reduceStreamEvent queues permission.asked, clears on permission.replied, and ignores stale session events', () => {
  const s0 = createInitialStreamState();

  // User message echo should not leak into streaming assistant text
  const s1 = reduceStreamEvent(
    s0,
    {
      type: 'message.updated',
      properties: { sessionID: 'sess-1', info: { id: 'msg-user', role: 'user' } },
    },
    'sess-1',
  );
  const s2 = reduceStreamEvent(
    s1,
    {
      type: 'message.part.updated',
      properties: {
        sessionID: 'sess-1',
        part: { id: 'part-u1', sessionID: 'sess-1', messageID: 'msg-user', type: 'text', text: 'USER PROMPT' },
      },
    },
    'sess-1',
  );
  assert.equal(s2.streamingText, '');

  // Assistant text update + delta for active session
  const s3 = reduceStreamEvent(
    s2,
    {
      type: 'message.part.updated',
      properties: {
        sessionID: 'sess-1',
        part: { id: 'part-a1', sessionID: 'sess-1', messageID: 'msg-asst', type: 'text', text: 'Hello ' },
      },
    },
    'sess-1',
  );
  const s4 = reduceStreamEvent(
    s3,
    {
      type: 'message.part.delta',
      properties: {
        sessionID: 'sess-1',
        messageID: 'msg-asst',
        partID: 'part-a1',
        field: 'text',
        delta: 'Rust!',
      },
    },
    'sess-1',
  );
  assert.equal(s4.streamingText, 'Hello Rust!');

  // Stale session event is ignored completely
  const sStale = reduceStreamEvent(
    s4,
    {
      type: 'message.part.delta',
      properties: {
        sessionID: 'sess-old',
        messageID: 'msg-old',
        partID: 'part-old',
        field: 'text',
        delta: 'STALE',
      },
    },
    'sess-1',
  );
  assert.equal(sStale.streamingText, 'Hello Rust!');

  // Permission asked and replied
  const sPerm = reduceStreamEvent(
    sStale,
    {
      type: 'permission.asked',
      properties: {
        id: 'perm-1',
        sessionID: 'sess-1',
        permission: 'bash',
        patterns: ['cargo test'],
        metadata: { command: 'cargo test' },
        always: [],
      },
    },
    'sess-1',
  );
  assert.equal(sPerm.pendingPermissions.length, 1);
  assert.equal(sPerm.pendingPermissions[0]?.id, 'perm-1');

  const sReplied = reduceStreamEvent(
    sPerm,
    {
      type: 'permission.replied',
      properties: {
        sessionID: 'sess-1',
        requestID: 'perm-1',
        reply: 'once',
      },
    },
    'sess-1',
  );
  assert.equal(sReplied.pendingPermissions.length, 0);

  const sIdle = reduceStreamEvent(
    sReplied,
    {
      type: 'session.idle',
      properties: { sessionID: 'sess-1' },
    },
    'sess-1',
  );
  assert.equal(sIdle.isStreaming, false);
});
