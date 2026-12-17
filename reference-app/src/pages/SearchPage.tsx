import { useMemo, useState } from 'react';
import { Link, useSearchParams } from 'react-router-dom';
import { Clock, Filter, Search, Trash2, X } from 'lucide-react';
import { Badge, DifficultyBadge } from '@/components/ui/Badge';
import { HighlightText } from '@/components/ui/HighlightText';
import { useVault } from '@/context/VaultContext';
import type { SearchDocType } from '@/lib/searchEngine';
import type { Difficulty } from '@/types/content';

const EMPTY_SUGGESTIONS = [
  'String vs &str',
  'Vec<T>',
  'HashMap<K, V>',
  'unwrap vs expect',
  'From and Into',
  'where clauses',
  'Box<dyn Trait>',
  'Deref coercion',
  'Rc vs Arc',
  'Mutex vs RwLock',
  'tokio::spawn',
  'Serde rename',
  'Axum extractors',
  'SQLx transactions',
  'JWT validation',
];

export function SearchPage() {
  const [searchParams, setSearchParams] = useSearchParams();
  const initialQ = searchParams.get('q') ?? '';
  const [query, setQuery] = useState(initialQ);
  const [typeFilter, setTypeFilter] = useState<SearchDocType | 'all'>('all');
  const [categoryFilter, setCategoryFilter] = useState<string>('all');
  const [projectFilter, setProjectFilter] = useState<string>('all');
  const [difficultyFilter, setDifficultyFilter] = useState<Difficulty | 'all'>('all');

  const { content, searchIndex, pkm, recordSearchQuery, clearSearchHistory } = useVault();

  const results = useMemo(
    () =>
      searchIndex.search(query, {
        type: typeFilter,
        category: categoryFilter,
        project: projectFilter,
        difficulty: difficultyFilter,
      }),
    [searchIndex, query, typeFilter, categoryFilter, projectFilter, difficultyFilter],
  );

  const suggestions = useMemo(() => searchIndex.suggest(query, 5), [searchIndex, query]);

  const applyQuery = (nextQ: string, saveHistory = false) => {
    setQuery(nextQ);
    if (nextQ.trim()) {
      setSearchParams({ q: nextQ.trim() });
      if (saveHistory) recordSearchQuery(nextQ.trim());
    } else {
      setSearchParams({});
    }
  };

  return (
    <div className="mx-auto max-w-5xl space-y-6">
      <div className="space-y-2">
        <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">Global Search</h1>
        <p className="text-sm text-slate-600 dark:text-slate-400">
          Instant local full-text search across topics, syntax, Rust code snippets, projects, compiler errors,
          comparisons, and personal notes.
        </p>
      </div>

      {/* Search bar + filters */}
      <div className="space-y-3 rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
        <form
          onSubmit={(e) => {
            e.preventDefault();
            applyQuery(query, true);
          }}
          className="flex items-center gap-2 rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 focus-within:border-orange-500 dark:border-slate-700 dark:bg-[#090d16]"
        >
          <Search className="h-4 w-4 shrink-0 text-orange-500" />
          <input
            type="text"
            value={query}
            onChange={(e) => applyQuery(e.target.value, false)}
            placeholder="Type any concept, error code (E0507), trait, crate, or snippet..."
            className="w-full bg-transparent text-sm text-slate-900 placeholder-slate-400 outline-none dark:text-white"
            autoFocus
          />
          {query ? (
            <button
              type="button"
              onClick={() => applyQuery('')}
              className="rounded p-1 text-slate-400 hover:text-slate-700 dark:hover:text-slate-200"
              aria-label="Clear search"
            >
              <X className="h-4 w-4" />
            </button>
          ) : null}
        </form>

        {suggestions.length > 0 && query.trim().length > 1 ? (
          <div className="flex flex-wrap items-center gap-1.5 text-xs">
            <span className="text-slate-400">Suggestions:</span>
            {suggestions.map((sug) => (
              <button
                key={sug}
                type="button"
                onClick={() => applyQuery(sug, true)}
                className="rounded border border-slate-200 bg-slate-50 px-2 py-0.5 text-slate-600 hover:border-orange-500/40 dark:border-slate-800 dark:bg-slate-900 dark:text-slate-300"
              >
                {sug}
              </button>
            ))}
          </div>
        ) : null}

        <div className="grid gap-2.5 pt-1 sm:grid-cols-2 lg:grid-cols-4">
          <label className="block text-xs">
            <span className="mb-1 flex items-center gap-1 font-medium text-slate-500">
              <Filter className="h-3 w-3" /> Content Type
            </span>
            <select
              value={typeFilter}
              onChange={(e) => setTypeFilter(e.target.value as SearchDocType | 'all')}
              className="w-full rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs text-slate-800 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
            >
              <option value="all">All Types</option>
              <option value="topic">Topics</option>
              <option value="syntax">Syntax Reference</option>
              <option value="comparison">Comparisons</option>
              <option value="error">Error Cookbook</option>
              <option value="snippet">Code Snippets</option>
              <option value="project">Projects</option>
              <option value="note">Personal Notes</option>
            </select>
          </label>

          <label className="block text-xs">
            <span className="mb-1 block font-medium text-slate-500">Category</span>
            <select
              value={categoryFilter}
              onChange={(e) => setCategoryFilter(e.target.value)}
              className="w-full rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs text-slate-800 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
            >
              <option value="all">All Categories</option>
              {content.categories.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.title}
                </option>
              ))}
            </select>
          </label>

          <label className="block text-xs">
            <span className="mb-1 block font-medium text-slate-500">Project</span>
            <select
              value={projectFilter}
              onChange={(e) => setProjectFilter(e.target.value)}
              className="w-full rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs text-slate-800 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
            >
              <option value="all">All Projects</option>
              {content.projects.map((p) => (
                <option key={p.id} value={p.id}>
                  {String(p.lessonNumber).padStart(2, '0')} — {p.title}
                </option>
              ))}
            </select>
          </label>

          <label className="block text-xs">
            <span className="mb-1 block font-medium text-slate-500">Difficulty</span>
            <select
              value={difficultyFilter}
              onChange={(e) => setDifficultyFilter(e.target.value as Difficulty | 'all')}
              className="w-full rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs text-slate-800 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
            >
              <option value="all">All Difficulties</option>
              <option value="beginner">Beginner</option>
              <option value="intermediate">Intermediate</option>
              <option value="advanced">Advanced</option>
            </select>
          </label>
        </div>
      </div>

      {/* Empty query state: history + suggested queries */}
      {!query.trim() ? (
        <div className="space-y-6">
          {pkm.searchHistory.length > 0 ? (
            <section className="rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
              <div className="mb-2.5 flex items-center justify-between">
                <h2 className="flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-slate-500">
                  <Clock className="h-3.5 w-3.5" /> Recent Searches
                </h2>
                <button
                  type="button"
                  onClick={clearSearchHistory}
                  className="inline-flex items-center gap-1 text-xs text-slate-400 hover:text-rose-500"
                >
                  <Trash2 className="h-3 w-3" /> Clear
                </button>
              </div>
              <div className="flex flex-wrap gap-2">
                {pkm.searchHistory.map((h) => (
                  <button
                    key={h}
                    type="button"
                    onClick={() => applyQuery(h, true)}
                    className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700 hover:border-orange-500/40 dark:border-slate-800 dark:bg-slate-900 dark:text-slate-200"
                  >
                    {h}
                  </button>
                ))}
              </div>
            </section>
          ) : null}

          <section className="rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
            <h2 className="mb-3 text-sm font-semibold text-slate-900 dark:text-white">Popular Reference Queries</h2>
            <div className="flex flex-wrap gap-2">
              {EMPTY_SUGGESTIONS.map((sq) => (
                <button
                  key={sq}
                  type="button"
                  onClick={() => applyQuery(sq, true)}
                  className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700 transition hover:border-orange-500/50 hover:text-orange-600 dark:border-slate-800 dark:bg-slate-900 dark:text-slate-300 dark:hover:text-orange-300"
                >
                  {sq}
                </button>
              ))}
            </div>
          </section>
        </div>
      ) : (
        <div className="space-y-3">
          <div className="text-xs text-slate-500">
            Found <strong className="text-slate-900 dark:text-white">{results.length}</strong> result(s) for "{query}"
          </div>

          {results.length === 0 ? (
            <div className="rounded-xl border border-dashed border-slate-300 p-8 text-center text-sm text-slate-500 dark:border-slate-700">
              No matches found with current filters. Try clearing filters or searching another term.
            </div>
          ) : (
            <div className="space-y-3">
              {results.map((r) => (
                <Link
                  key={r.doc.key}
                  to={r.doc.url}
                  onClick={() => recordSearchQuery(query)}
                  className="block rounded-xl border border-slate-200 bg-white p-4 transition hover:border-orange-500/50 dark:border-slate-800 dark:bg-[#0f1523]"
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="flex flex-wrap items-center gap-2">
                      <Badge variant="accent">{r.doc.type}</Badge>
                      <h3 className="text-base font-semibold text-slate-900 dark:text-white">
                        <HighlightText text={r.doc.title} terms={r.terms} />
                      </h3>
                    </div>
                    {r.doc.difficulty ? <DifficultyBadge difficulty={r.doc.difficulty} /> : null}
                  </div>

                  <p className="mt-1.5 text-xs leading-relaxed text-slate-600 dark:text-slate-300">
                    <HighlightText text={r.doc.subtitle} terms={r.terms} />
                  </p>

                  {r.matchingSnippet ? (
                    <pre className="mt-2.5 overflow-x-auto rounded-lg border border-slate-200 bg-slate-50 p-2.5 font-mono text-xs text-slate-800 dark:border-slate-800 dark:bg-[#090d16] dark:text-slate-200">
                      <HighlightText text={r.matchingSnippet} terms={r.terms} />
                    </pre>
                  ) : null}

                  {r.doc.tags.length > 0 ? (
                    <div className="mt-2.5 flex flex-wrap gap-1.5">
                      {r.doc.tags.slice(0, 6).map((tag) => (
                        <span
                          key={tag}
                          className="rounded bg-slate-100 px-1.5 py-0.5 font-mono text-[10px] text-slate-500 dark:bg-slate-800 dark:text-slate-400"
                        >
                          #{tag}
                        </span>
                      ))}
                    </div>
                  ) : null}
                </Link>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
