import { createHighlighterCore, type HighlighterCore } from 'shiki/core';
import { createJavaScriptRegexEngine } from 'shiki/engine/javascript';
import langBash from '@shikijs/langs/bash';
import langJson from '@shikijs/langs/json';
import langRust from '@shikijs/langs/rust';
import langSql from '@shikijs/langs/sql';
import langToml from '@shikijs/langs/toml';
import langYaml from '@shikijs/langs/yaml';
import themeDark from '@shikijs/themes/github-dark-default';
import themeLight from '@shikijs/themes/github-light-default';

let highlighterPromise: Promise<HighlighterCore> | null = null;

export function getShikiHighlighter(): Promise<HighlighterCore> {
  if (!highlighterPromise) {
    highlighterPromise = createHighlighterCore({
      themes: [themeDark, themeLight],
      langs: [langRust, langToml, langSql, langBash, langJson, langYaml],
      engine: createJavaScriptRegexEngine(),
    });
  }
  return highlighterPromise;
}

export function normalizeLanguage(lang?: string): string {
  const lower = (lang ?? 'rust').toLowerCase().trim();
  if (lower === 'rs' || lower === 'rust') return 'rust';
  if (lower === 'sh' || lower === 'shell' || lower === 'powershell' || lower === 'ps1' || lower === 'bash') {
    return 'bash';
  }
  if (lower === 'yml' || lower === 'yaml') return 'yaml';
  if (['toml', 'sql', 'json'].includes(lower)) return lower;
  return 'rust';
}

export async function highlightCode(
  code: string,
  lang: string | undefined,
  themeMode: 'dark' | 'light',
): Promise<string> {
  const highlighter = await getShikiHighlighter();
  const normalized = normalizeLanguage(lang);
  const theme = themeMode === 'dark' ? 'github-dark-default' : 'github-light-default';
  return highlighter.codeToHtml(code, {
    lang: normalized,
    theme,
  });
}
