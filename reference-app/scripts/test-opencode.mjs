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

  // V2 events: session.next.text.delta, permission.v2.asked/replied, session.next.step.failed
  const v2Start = createInitialStreamState(true);
  const v2Delta = reduceStreamEvent(
    v2Start,
    {
      data: {
        type: 'session.next.text.delta',
        data: {
          sessionID: 'sess-v2',
          assistantMessageID: 'asst-1',
          textID: 'txt-1',
          delta: 'Borrowing ',
        },
      },
    },
    'sess-v2',
  );
  assert.equal(v2Delta.streamingText, 'Borrowing ');

  const v2Perm = reduceStreamEvent(
    v2Delta,
    {
      type: 'permission.v2.asked',
      data: {
        id: 'perm-v2',
        sessionID: 'sess-v2',
        action: 'bash',
        resources: ['cargo check'],
        metadata: { command: 'cargo check' },
      },
    },
    'sess-v2',
  );
  assert.equal(v2Perm.pendingPermissions.length, 1);
  assert.equal(v2Perm.pendingPermissions[0]?.permission, 'bash');
  assert.deepEqual(v2Perm.pendingPermissions[0]?.patterns, ['cargo check']);

  const v2Replied = reduceStreamEvent(
    v2Perm,
    {
      type: 'permission.v2.replied',
      data: { sessionID: 'sess-v2', requestID: 'perm-v2', reply: 'once' },
    },
    'sess-v2',
  );
  assert.equal(v2Replied.pendingPermissions.length, 0);

  const v2Failed = reduceStreamEvent(
    v2Replied,
    {
      type: 'session.next.step.failed',
      data: {
        sessionID: 'sess-v2',
        assistantMessageID: 'asst-1',
        error: { message: 'Model execution failed' },
      },
    },
    'sess-v2',
  );
  assert.equal(v2Failed.isStreaming, false);
  assert.equal(v2Failed.error, 'Model execution failed');

  // Tool activity and step completion
  const toolCalled = reduceStreamEvent(
    createInitialStreamState(true),
    {
      type: 'session.next.tool.called',
      data: {
        sessionID: 'sess-tools',
        assistantMessageID: 'a1',
        callID: 'c1',
        tool: 'read',
        input: { filePath: 'lessons/05_ownership/src/main.rs' },
      },
    },
    'sess-tools',
  );
  assert.match(toolCalled.activeToolStatus ?? '', /read/i);
  assert.match(toolCalled.activeToolStatus ?? '', /lessons\/05_ownership\/src\/main\.rs/);

  const toolCallsStepEnded = reduceStreamEvent(
    toolCalled,
    {
      type: 'session.next.step.ended',
      data: { sessionID: 'sess-tools', assistantMessageID: 'a1', finish: 'tool-calls' },
    },
    'sess-tools',
  );
  assert.equal(toolCallsStepEnded.isStreaming, true);

  const finalStepEnded = reduceStreamEvent(
    toolCallsStepEnded,
    {
      type: 'session.next.step.ended',
      data: { sessionID: 'sess-tools', assistantMessageID: 'a1', finish: 'stop' },
    },
    'sess-tools',
  );
  assert.equal(finalStepEnded.isStreaming, false);
  assert.equal(finalStepEnded.activeToolStatus, null);
  assert.equal(finalStepEnded.toolEvents.length, 1);

  // Question asked / replied / rejected
  const qAsked = reduceStreamEvent(
    createInitialStreamState(true),
    {
      type: 'question.v2.asked',
      data: {
        id: 'q-1',
        sessionID: 'sess-q',
        questions: [
          {
            header: 'Rust Edition',
            question: 'Which Rust edition do you want?',
            options: [{ label: '2024', description: 'Latest edition' }],
          },
        ],
      },
    },
    'sess-q',
  );
  assert.equal(qAsked.pendingQuestions.length, 1);
  assert.equal(qAsked.pendingQuestions[0]?.id, 'q-1');
  assert.equal(qAsked.pendingQuestions[0]?.questions[0]?.header, 'Rust Edition');

  const qReplied = reduceStreamEvent(
    qAsked,
    {
      type: 'question.v2.replied',
      data: { sessionID: 'sess-q', requestID: 'q-1', answers: [['2024']] },
    },
    'sess-q',
  );
  assert.equal(qReplied.pendingQuestions.length, 0);
});

import {
  checkOpencodeHealth,
  createConfiguredClient,
  createOpencodeSession,
  deleteOpencodeSession,
  fetchOpencodeSessions,
  fetchPendingQuestions,
  fetchSessionMessages,
  formatPermissionMetadata,
  isPromptBusy,
  mergePendingPermissions,
  mergePendingQuestions,
  rejectQuestion,
  replyToPermission,
  replyToQuestion,
  sendSessionPrompt,
  subscribeSessionEvents,
} from '../src/lib/opencodeClient.ts';

test('createConfiguredClient preserves Content-Type alongside Basic Authorization header and cache no-store', async () => {
  const captured = [];
  const previousFetch = globalThis.fetch;
  globalThis.fetch = async (input, init) => {
    const req = input instanceof Request ? input : new Request(input, init);
    captured.push({
      url: req.url,
      cache: req.cache,
      contentType: req.headers.get('content-type'),
      authorization: req.headers.get('authorization'),
    });
    return new Response(JSON.stringify({ data: { id: 'sess-created' } }), {
      status: 200,
      headers: { 'Content-Type': 'application/json' },
    });
  };

  try {
    const client = createConfiguredClient({
      baseUrl: 'http://localhost:4096',
      password: 'secret',
    });
    await client.v2.session.prompt({ sessionID: 's1', prompt: { text: 'Explain &' } });
    assert.equal(captured.length, 1);
    assert.match(captured[0]?.url ?? '', /\/api\/session\/s1\/prompt$/);
    assert.equal(captured[0]?.cache, 'no-store');
    assert.equal(captured[0]?.contentType, 'application/json');
    assert.equal(captured[0]?.authorization, `Basic ${btoa('opencode:secret')}`);
  } finally {
    globalThis.fetch = previousFetch;
  }
});

test('checkOpencodeHealth uses /api/location and createOpencodeSession sends JSON object body', async () => {
  const seenUrls = [];
  let createBody = '';
  const previousFetch = globalThis.fetch;
  globalThis.fetch = async (input) => {
    const url = input instanceof Request ? input.url : String(input);
    seenUrls.push(url);
    if (url.endsWith('/api/location')) {
      return new Response(JSON.stringify({ directory: 'C:\\repo' }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      });
    }
    if (url.endsWith('/api/session')) {
      createBody = input instanceof Request ? await input.text() : '';
      return new Response(JSON.stringify({ data: { id: 'sess-v2-1' } }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      });
    }
    return new Response('<html></html>', { status: 404, headers: { 'Content-Type': 'text/html' } });
  };

  try {
    const health = await checkOpencodeHealth({ baseUrl: 'http://127.0.0.1:4096' });
    assert.equal(health.status, 'connected');
    const sessionId = await createOpencodeSession({ baseUrl: 'http://127.0.0.1:4096' });
    assert.equal(sessionId, 'sess-v2-1');
    assert.deepEqual(JSON.parse(createBody), {});
    assert.ok(seenUrls.some((u) => u.endsWith('/api/location')));
    assert.ok(seenUrls.some((u) => u.endsWith('/api/session')));
  } finally {
    globalThis.fetch = previousFetch;
  }
});

test('sendSessionPrompt sends flat text payload (with nested prompt fallback) and surfaces v2 Assistant error', async () => {
  const promptBodies = [];
  let prompted = false;
  const previousFetch = globalThis.fetch;
  globalThis.fetch = async (input) => {
    const url = input instanceof Request ? input.url : String(input);
    const method = input instanceof Request ? input.method : 'GET';
    if (url.endsWith('/api/session/sess-1/prompt') && method === 'POST') {
      prompted = true;
      const bodyText = input instanceof Request ? await input.text() : '';
      promptBodies.push(JSON.parse(bodyText));
      return new Response(JSON.stringify({ data: { id: 'msg-user' } }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      });
    }
    if (url.endsWith('/api/session/sess-1/message') && method === 'GET') {
      const data = prompted
        ? [
            {
              id: 'msg-user',
              type: 'user',
              time: { created: 1700000000000 },
              text: 'Explain &',
            },
            {
              id: 'msg-err',
              type: 'assistant',
              time: { created: 1700000001000 },
              agent: 'build',
              model: { providerID: 'p', id: 'm' },
              content: [],
              error: { name: 'ProviderAuthError', data: { message: 'Missing provider API key' } },
            },
          ]
        : [];
      return new Response(JSON.stringify({ data }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      });
    }
    if (url.endsWith('/api/session/sess-1/permission/perm-1/reply') && method === 'POST') {
      return new Response(JSON.stringify({ data: true }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      });
    }
    return new Response('{}', { status: 404 });
  };

  try {
    const promptRes = await sendSessionPrompt(
      { baseUrl: 'http://localhost:4096' },
      { sessionID: 'sess-1', promptText: 'Explain &' },
    );
    assert.deepEqual(promptBodies, [{ text: 'Explain &' }]);
    assert.equal(promptRes.error, 'Missing provider API key');

    const history = await fetchSessionMessages({ baseUrl: 'http://localhost:4096' }, 'sess-1');
    assert.equal(history.length, 2);
    assert.equal(history[1]?.error, 'Missing provider API key');

    await replyToPermission({ baseUrl: 'http://localhost:4096' }, 'sess-1', 'perm-1', 'once');
  } finally {
    globalThis.fetch = previousFetch;
  }
});

test('mergePendingPermissions deduplicates existing requests and isPromptBusy stays true while controller active', () => {
  const existing = [
    { id: 'perm-1', sessionID: 's1', permission: 'bash', patterns: ['cargo test'], metadata: {}, always: [] },
  ];
  const polled = [
    { id: 'perm-1', sessionID: 's1', permission: 'bash', patterns: ['cargo test'], metadata: {}, always: [] },
    { id: 'perm-2', sessionID: 's1', permission: 'edit', patterns: ['src/main.rs'], metadata: {}, always: [] },
  ];
  const merged = mergePendingPermissions(existing, polled);
  assert.deepEqual(
    merged.map((p) => p.id),
    ['perm-1', 'perm-2'],
  );

  assert.equal(isPromptBusy(false, true), true);
  assert.equal(isPromptBusy(true, false), true);
  assert.equal(isPromptBusy(false, false), false);
});

test('formatPermissionMetadata extracts readable entries from permission metadata', () => {
  const entries = formatPermissionMetadata({
    command: 'cargo test --workspace',
    cwd: '/repo',
    nested: { ignored: true },
    empty: '   ',
  });
  assert.deepEqual(entries, [
    { key: 'command', value: 'cargo test --workspace' },
    { key: 'cwd', value: '/repo' },
  ]);
});

test('sendSessionPrompt completes via settledPromise and message polling without calling /wait', async () => {
  let waitCalls = 0;
  let messageCalls = 0;
  let prompted = false;
  const previousFetch = globalThis.fetch;
  globalThis.fetch = async (input) => {
    const url = input instanceof Request ? input.url : String(input);
    const method = input instanceof Request ? input.method : 'GET';
    if (url.endsWith('/api/session/sess-cache/prompt') && method === 'POST') {
      prompted = true;
      return new Response(JSON.stringify({ data: { id: 'msg-u1' } }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      });
    }
    if (url.endsWith('/api/session/sess-cache/wait') && method === 'POST') {
      waitCalls++;
      return new Response('Not Found', { status: 404, statusText: 'Not Found' });
    }
    if (url.endsWith('/api/session/sess-cache/message') && method === 'GET') {
      messageCalls++;
      const data = prompted
        ? [
            { id: 'msg-u1', type: 'user', time: { created: 1000 }, text: 'Hi' },
            {
              id: 'msg-a1',
              type: 'assistant',
              time: { created: 1001, completed: 1002 },
              agent: 'build',
              model: { providerID: 'p', id: 'm' },
              finish: 'stop',
              content: [{ type: 'text', id: 't1', text: 'Done!' }],
            },
          ]
        : [];
      return new Response(JSON.stringify({ data }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      });
    }
    return new Response('Not Found', { status: 404 });
  };

  try {
    const started = Date.now();
    const res1 = await sendSessionPrompt(
      { baseUrl: 'http://127.0.0.1:4096' },
      {
        sessionID: 'sess-cache',
        promptText: 'Hi',
        pollIntervalMs: 5000,
        settledPromise: Promise.resolve(),
      },
    );
    assert.equal(res1.text, 'Done!');
    assert.equal(waitCalls, 0);
    assert.ok(Date.now() - started < 1000, 'Expected settledPromise to bypass long poll wait');
    assert.ok(messageCalls >= 1);
  } finally {
    globalThis.fetch = previousFetch;
  }
});

test('subscribeSessionEvents connects directly to /api/event without probing /api/session/{id}/event', async () => {
  const seenUrls = [];
  const received = [];
  const controller = new AbortController();
  const previousFetch = globalThis.fetch;

  globalThis.fetch = async (input) => {
    const url = input instanceof Request ? input.url : String(input);
    seenUrls.push(url);
    if (url.endsWith('/api/event')) {
      const encoder = new TextEncoder();
      const stream = new ReadableStream({
        start(ctrl) {
          ctrl.enqueue(
            encoder.encode(
              'data: {"type":"session.next.text.delta","data":{"sessionID":"sess-404","assistantMessageID":"a1","textID":"t1","delta":"OK"}}\n\n',
            ),
          );
          ctrl.close();
        },
      });
      return new Response(stream, {
        status: 200,
        headers: { 'Content-Type': 'text/event-stream' },
      });
    }
    return new Response('Not Found', { status: 404 });
  };

  try {
    await subscribeSessionEvents(
      { baseUrl: 'http://127.0.0.1:4096' },
      'sess-404',
      (evt) => {
        received.push(evt);
        controller.abort();
      },
      controller.signal,
    );
    assert.equal(seenUrls.some((u) => u.endsWith('/api/session/sess-404/event')), false);
    assert.ok(seenUrls.some((u) => u.endsWith('/api/event')));
    assert.equal(received.length, 1);
  } finally {
    globalThis.fetch = previousFetch;
  }
});

test('fetchOpencodeSessions, fetchPendingQuestions, replyToQuestion, and rejectQuestion use v2 /api endpoints', async () => {
  const seen = [];
  const previousFetch = globalThis.fetch;
  globalThis.fetch = async (input) => {
    const url = input instanceof Request ? input.url : String(input);
    const method = input instanceof Request ? input.method : 'GET';
    seen.push(`${method} ${new URL(url).pathname}`);

    if (url.includes('/api/session?') || url.endsWith('/api/session')) {
      return new Response(
        JSON.stringify({
          data: [
            { id: 'sess-old', time: { created: 1000, updated: 1500 }, agent: 'build' },
            { id: 'sess-new', time: { created: 2000, updated: 3000 }, model: { providerID: 'openai', id: 'gpt-5' } },
          ],
          cursor: {},
        }),
        { status: 200, headers: { 'Content-Type': 'application/json' } },
      );
    }
    if (url.endsWith('/api/session/sess-new/question') && method === 'GET') {
      return new Response(
        JSON.stringify({
          data: [
            {
              id: 'q-99',
              sessionID: 'sess-new',
              questions: [
                {
                  header: 'Scope',
                  question: 'Explain borrow checker only?',
                  options: [{ label: 'Yes', description: 'Focus on ownership' }],
                },
              ],
            },
          ],
        }),
        { status: 200, headers: { 'Content-Type': 'application/json' } },
      );
    }
    if (url.endsWith('/api/session/sess-new/question/q-99/reply') && method === 'POST') {
      const body = input instanceof Request ? await input.text() : '';
      assert.deepEqual(JSON.parse(body), { answers: [['Yes']] });
      return new Response(JSON.stringify({ data: true }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      });
    }
    if (url.endsWith('/api/session/sess-new/question/q-99/reject') && method === 'POST') {
      return new Response(JSON.stringify({ data: true }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      });
    }
    return new Response('Not Found', { status: 404 });
  };

  try {
    const sessions = await fetchOpencodeSessions({ baseUrl: 'http://127.0.0.1:4096' });
    assert.deepEqual(
      sessions.map((s) => s.id),
      ['sess-new', 'sess-old'],
    );
    assert.equal(sessions[0]?.modelLabel, 'openai/gpt-5');

    const questions = await fetchPendingQuestions({ baseUrl: 'http://127.0.0.1:4096' }, 'sess-new');
    assert.equal(questions.length, 1);
    assert.equal(questions[0]?.id, 'q-99');

    const merged = mergePendingQuestions(questions, questions);
    assert.equal(merged.length, 1);

    await replyToQuestion({ baseUrl: 'http://127.0.0.1:4096' }, 'sess-new', 'q-99', [['Yes']]);
    await rejectQuestion({ baseUrl: 'http://127.0.0.1:4096' }, 'sess-new', 'q-99');
    assert.ok(seen.includes('POST /api/session/sess-new/question/q-99/reply'));
    assert.ok(seen.includes('POST /api/session/sess-new/question/q-99/reject'));
  } finally {
    globalThis.fetch = previousFetch;
  }
});

test('fetchPendingQuestions caches 404 per baseUrl and skips subsequent GET /question calls', async () => {
  let questionCalls = 0;
  const previousFetch = globalThis.fetch;
  globalThis.fetch = async (input) => {
    const url = input instanceof Request ? input.url : String(input);
    if (url.endsWith('/question')) {
      questionCalls++;
      return new Response('Not Found', { status: 404, statusText: 'Not Found' });
    }
    return new Response('Not Found', { status: 404 });
  };

  try {
    const first = await fetchPendingQuestions({ baseUrl: 'http://127.0.0.1:4096' }, 'sess-q-404');
    assert.deepEqual(first, []);
    assert.equal(questionCalls, 1);

    const second = await fetchPendingQuestions({ baseUrl: 'http://127.0.0.1:4096' }, 'sess-q-404');
    assert.deepEqual(second, []);
    assert.equal(questionCalls, 1);
  } finally {
    globalThis.fetch = previousFetch;
  }
});

test('deleteOpencodeSession calls DELETE /api/session/{id} and hides locally on 404/405', async () => {
  const seen = [];
  const previousFetch = globalThis.fetch;
  globalThis.fetch = async (input, init) => {
    const url = input instanceof Request ? input.url : String(input);
    const method = input instanceof Request ? input.method : (init?.method ?? 'GET');
    seen.push(`${method} ${new URL(url).pathname}`);

    if (method === 'DELETE' && url.endsWith('/api/session/sess-del-ok')) {
      return new Response(null, { status: 204 });
    }
    if (method === 'DELETE' && url.endsWith('/api/session/sess-del-404')) {
      return new Response('Not Found', { status: 404 });
    }
    if (method === 'GET' && (url.includes('/api/session?') || url.endsWith('/api/session'))) {
      return new Response(
        JSON.stringify({
          data: [
            { id: 'sess-keep', time: { created: 1000, updated: 1500 } },
            { id: 'sess-del-404', time: { created: 2000, updated: 2500 } },
          ],
          cursor: {},
        }),
        { status: 200, headers: { 'Content-Type': 'application/json' } },
      );
    }
    return new Response('Not Found', { status: 404 });
  };

  try {
    const resOk = await deleteOpencodeSession({ baseUrl: 'http://127.0.0.1:4096' }, 'sess-del-ok');
    assert.deepEqual(resOk, { deletedOnServer: true, hiddenLocally: false });

    const res404 = await deleteOpencodeSession({ baseUrl: 'http://127.0.0.1:4096' }, 'sess-del-404');
    assert.deepEqual(res404, { deletedOnServer: false, hiddenLocally: true });

    const listAfter = await fetchOpencodeSessions({ baseUrl: 'http://127.0.0.1:4096' });
    assert.deepEqual(
      listAfter.map((s) => s.id),
      ['sess-keep'],
    );
    assert.ok(seen.includes('DELETE /api/session/sess-del-ok'));
    assert.ok(seen.includes('DELETE /api/session/sess-del-404'));
  } finally {
    globalThis.fetch = previousFetch;
  }
});
