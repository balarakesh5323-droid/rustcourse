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
