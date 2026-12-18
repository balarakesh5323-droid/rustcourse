import { useEffect, useMemo, useRef, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { ArrowRight, Clock, Search, Sparkles, X } from 'lucide-react';
import { HighlightText } from '@/components/ui/HighlightText';
import { usePlayground } from '@/context/PlaygroundContext';
import { useVault } from '@/context/VaultContext';

const SUGGESTED_QUERIES = [
  'String vs &str',
  'Arc<Mutex<T>>',
  'Future is not Send',
  'From and Into',
  'Axum extractors',
  'SQLx transactions',
  'Serde rename',
  'JWT validation',
];

export function CommandPalette() {
  const { isCommandOpen, setCommandOpen, searchIndex, pkm, recordSearchQuery } = useVault();
  const { openSnippetInPlayground } = usePlayground();
  const [query, setQuery] = useState('');
  const [selectedIdx, setSelectedIdx] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const navigate = useNavigate();

  const results = useMemo(() => searchIndex.search(query).slice(0, 12), [searchIndex, query]);

  useEffect(() => {
    if (isCommandOpen) {
      setSelectedIdx(0);
      window.setTimeout(() => inputRef.current?.focus(), 10);
    } else {
      setQuery('');
    }
  }, [isCommandOpen]);

  useEffect(() => {
    setSelectedIdx(0);
  }, [query]);

  if (!isCommandOpen) return null;

  const openTarget = (url: string, q?: string) => {
    if (q && q.trim()) recordSearchQuery(q.trim());
    setCommandOpen(false);
    navigate(url);
  };

  const askPlayground = (questionText = '') => {
    openSnippetInPlayground({
      code: '',
      mode: 'freeform',
      question: questionText.trim(),
    });
    setCommandOpen(false);
    navigate('/playground');
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Escape') {
      setCommandOpen(false);
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      setSelectedIdx((i) => Math.min(i + 1, Math.max(0, results.length - 1)));
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      setSelectedIdx((i) => Math.max(i - 1, 0));
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const picked = results[selectedIdx];
      if (picked) {
        openTarget(picked.doc.url, query);
      } else if (query.trim()) {
        openTarget(`/search?q=${encodeURIComponent(query.trim())}`, query);
      }
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center bg-black/65 px-4 pt-16 backdrop-blur-xs"
      onClick={() => setCommandOpen(false)}
    >
      <div
        className="w-full max-w-2xl overflow-hidden rounded-xl border border-slate-200 bg-white shadow-2xl dark:border-slate-700 dark:bg-[#0f1523]"
        onClick={(e) => e.stopPropagation()}
        onKeyDown={handleKeyDown}
      >
        <div className="flex items-center gap-3 border-b border-slate-200 px-4 py-3 dark:border-slate-800">
          <Search className="h-5 w-5 shrink-0 text-orange-500" />
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search topics, Rust syntax, code snippets, errors, projects, notes..."
            className="w-full bg-transparent text-sm text-slate-900 placeholder-slate-400 outline-none dark:text-white"
          />
          {query ? (
            <button
              type="button"
              onClick={() => setQuery('')}
              className="rounded p-1 text-slate-400 hover:text-slate-700 dark:hover:text-slate-200"
            >
              <X className="h-4 w-4" />
            </button>
          ) : null}
          <button
            type="button"
            onClick={() => openTarget(`/search?q=${encodeURIComponent(query.trim())}`, query)}
            className="shrink-0 rounded-md bg-orange-500/15 px-2.5 py-1 text-xs font-medium text-orange-600 hover:bg-orange-500/25 dark:text-orange-300"
          >
            Full Search
          </button>
        </div>

        <div className="max-h-[60vh] overflow-y-auto p-2">
          {!query.trim() ? (
            <div className="space-y-4 p-2">
              {pkm.searchHistory.length > 0 ? (
                <div>
                  <div className="mb-1.5 flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wider text-slate-400">
                    <Clock className="h-3.5 w-3.5" />
                    Recent Searches
                  </div>
                  <div className="flex flex-wrap gap-1.5">
                    {pkm.searchHistory.slice(0, 6).map((h) => (
                      <button
                        key={h}
                        type="button"
                        onClick={() => setQuery(h)}
                        className="rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1 text-xs text-slate-700 hover:border-orange-500/40 dark:border-slate-800 dark:bg-slate-900 dark:text-slate-300"
                      >
                        {h}
                      </button>
                    ))}
                  </div>
                </div>
              ) : null}

              <div>
                <div className="mb-1.5 flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wider text-slate-400">
                  <Sparkles className="h-3.5 w-3.5 text-orange-500" />
                  Try Searching
                </div>
                <div className="grid grid-cols-2 gap-1.5 sm:grid-cols-4">
                  {SUGGESTED_QUERIES.map((sq) => (
                    <button
                      key={sq}
                      type="button"
                      onClick={() => setQuery(sq)}
                      className="truncate rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-left text-xs text-slate-700 transition hover:border-orange-500/50 hover:text-orange-600 dark:border-slate-800 dark:bg-slate-900/80 dark:text-slate-300 dark:hover:text-orange-300"
                    >
                      {sq}
                    </button>
                  ))}
                </div>
              </div>

              {pkm.preferences.enableOpencode ? (
                <div className="border-t border-slate-100 pt-3 dark:border-slate-800">
                  <button
                    type="button"
                    onClick={() => askPlayground('')}
                    className="flex w-full items-center justify-between rounded-lg border border-orange-500/30 bg-orange-500/10 px-3 py-2 text-left text-xs font-medium text-orange-700 transition hover:bg-orange-500/15 dark:text-orange-300"
                  >
                    <span className="flex items-center gap-2">
                      <Sparkles className="h-4 w-4 text-orange-500" />
                      Open AI Rust Playground (OpenCode)
                    </span>
                    <ArrowRight className="h-3.5 w-3.5" />
                  </button>
                </div>
              ) : null}
            </div>
          ) : results.length === 0 ? (
            <div className="space-y-4 p-8 text-center text-sm text-slate-500">
              <p>
                No matches for <span className="font-semibold text-slate-700 dark:text-slate-200">"{query}"</span>. Try
                keywords like <code className="text-orange-500">Result</code>,{' '}
                <code className="text-orange-500">FromRef</code>, or <code className="text-orange-500">Arc</code>.
              </p>
              {pkm.preferences.enableOpencode ? (
                <button
                  type="button"
                  onClick={() => askPlayground(query)}
                  className="inline-flex items-center gap-2 rounded-lg bg-orange-500 px-4 py-2 text-xs font-semibold text-white transition hover:bg-orange-600"
                >
                  <Sparkles className="h-3.5 w-3.5" />
                  Ask OpenCode about "{query.trim()}"
                </button>
              ) : null}
            </div>
          ) : (
            <div className="space-y-1">
              {results.map((r, idx) => {
                const active = idx === selectedIdx;
                return (
                  <button
                    key={r.doc.key}
                    type="button"
                    onMouseEnter={() => setSelectedIdx(idx)}
                    onClick={() => openTarget(r.doc.url, query)}
                    className={`flex w-full flex-col gap-1 rounded-lg px-3 py-2.5 text-left transition ${
                      active
                        ? 'bg-orange-500/12 ring-1 ring-orange-500/40'
                        : 'hover:bg-slate-100 dark:hover:bg-slate-800/60'
                    }`}
                  >
                    <div className="flex items-center justify-between gap-2">
                      <div className="flex min-w-0 items-center gap-2">
                        <span className="shrink-0 rounded bg-slate-200 px-1.5 py-0.5 font-mono text-[10px] font-semibold uppercase text-slate-700 dark:bg-slate-800 dark:text-slate-300">
                          {r.doc.type}
                        </span>
                        <span className="truncate text-sm font-semibold text-slate-900 dark:text-white">
                          <HighlightText text={r.doc.title} terms={r.terms} />
                        </span>
                      </div>
                      <ArrowRight className="h-3.5 w-3.5 shrink-0 text-slate-400" />
                    </div>
                    <p className="line-clamp-1 text-xs text-slate-500 dark:text-slate-400">
                      <HighlightText text={r.doc.subtitle} terms={r.terms} />
                    </p>
                    {r.matchingSnippet ? (
                      <pre className="mt-1 overflow-hidden rounded border border-slate-200 bg-slate-50 px-2 py-1 font-mono text-[11px] text-slate-700 dark:border-slate-800 dark:bg-slate-950 dark:text-slate-300">
                        {r.matchingSnippet}
                      </pre>
                    ) : null}
                  </button>
                );
              })}
              {pkm.preferences.enableOpencode ? (
                <button
                  type="button"
                  onClick={() => askPlayground(query)}
                  className="mt-2 flex w-full items-center justify-between rounded-lg border border-orange-500/30 bg-orange-500/10 px-3 py-2 text-left text-xs font-medium text-orange-700 transition hover:bg-orange-500/15 dark:text-orange-300"
                >
                  <span className="flex items-center gap-2">
                    <Sparkles className="h-3.5 w-3.5 text-orange-500" />
                    Ask OpenCode about "{query.trim()}"
                  </span>
                  <ArrowRight className="h-3.5 w-3.5" />
                </button>
              ) : null}
            </div>
          )}
        </div>

        <div className="flex items-center justify-between border-t border-slate-200 bg-slate-50 px-4 py-2 text-[11px] text-slate-500 dark:border-slate-800 dark:bg-slate-900/60">
          <span>{results.length > 0 ? `${results.length} top matches shown` : 'Local MiniSearch full-text index'}</span>
          <span>Enter to open • Esc to close</span>
        </div>
      </div>
    </div>
  );
}
