import { useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import {
  AlertTriangle,
  ArrowRight,
  Bookmark,
  BookOpen,
  Clock,
  Code2,
  FolderGit2,
  GitCompare,
  Layers,
  Search,
  Sparkles,
  Terminal,
} from 'lucide-react';
import { Badge, DifficultyBadge } from '@/components/ui/Badge';
import { useVault } from '@/context/VaultContext';

export function DashboardPage() {
  const { content, pkm, setCommandOpen, recordSearchQuery } = useVault();
  const [heroQuery, setHeroQuery] = useState('');
  const navigate = useNavigate();

  const bookmarkedTopics = content.topics.filter((t) => pkm.bookmarks.includes(t.id));
  const understoodCount = Object.values(pkm.topicStatuses).filter((s) => s === 'understood').length;
  const recentAddedTopics = [...content.topics]
    .sort((a, b) => (b.isCustom ? 1 : 0) - (a.isCustom ? 1 : 0) || b.lastUpdated.localeCompare(a.lastUpdated))
    .slice(0, 4);

  const frequentlyAccessed = [
    content.topics.find((t) => t.id === 'ownership-and-borrowing'),
    content.topics.find((t) => t.id === 'option-and-result-error-handling'),
    content.topics.find((t) => t.id === 'traits-and-generics'),
    content.topics.find((t) => t.id === 'postgresql-and-sqlx-crud'),
  ].filter((t): t is NonNullable<typeof t> => Boolean(t));

  const syntaxGroups = Array.from(new Set(content.syntax.map((s) => s.group)));

  const handleSearchSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const q = heroQuery.trim();
    if (!q) {
      setCommandOpen(true);
      return;
    }
    recordSearchQuery(q);
    navigate(`/search?q=${encodeURIComponent(q)}`);
  };

  return (
    <div className="mx-auto max-w-6xl space-y-8">
      {/* Hero & Search */}
      <section className="rounded-2xl border border-slate-200 bg-gradient-to-br from-white via-slate-50 to-orange-50/40 p-6 shadow-xs dark:border-slate-800 dark:from-[#0f1523] dark:via-[#0d1320] dark:to-[#1a1314]">
        <div className="flex flex-col gap-5 lg:flex-row lg:items-center lg:justify-between">
          <div className="max-w-2xl space-y-2">
            <div className="inline-flex items-center gap-2 rounded-full border border-orange-500/30 bg-orange-500/10 px-3 py-1 text-xs font-medium text-orange-600 dark:text-orange-300">
              <Sparkles className="h-3.5 w-3.5" />
              rustcourse Knowledge Base • Rust Edition 2024
            </div>
            <h1 className="text-2xl font-bold tracking-tight text-slate-900 sm:text-3xl dark:text-white">
              RustVault Developer Reference
            </h1>
            <p className="text-sm leading-relaxed text-slate-600 dark:text-slate-300">
              Instant local search, syntax templates, ownership guides, compiler error recipes, and line-referenced
              patterns extracted directly from your 25 Rust lessons.
            </p>
          </div>

          <form onSubmit={handleSearchSubmit} className="w-full max-w-md">
            <div className="flex items-center gap-2 rounded-xl border border-slate-300 bg-white px-3 py-2 shadow-xs focus-within:border-orange-500 dark:border-slate-700 dark:bg-[#090d16]">
              <Search className="h-4 w-4 shrink-0 text-orange-500" />
              <input
                type="text"
                value={heroQuery}
                onChange={(e) => setHeroQuery(e.target.value)}
                placeholder="Search Arc<Mutex<T>>, Axum, E0507, String vs &str..."
                className="w-full bg-transparent text-sm text-slate-900 placeholder-slate-400 outline-none dark:text-white"
              />
              <button
                type="submit"
                className="shrink-0 rounded-lg bg-orange-600 px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-orange-500"
              >
                Search
              </button>
            </div>
            <div className="mt-1.5 flex items-center justify-between px-1 text-[11px] text-slate-500">
              <span>Press Ctrl+K anywhere for command palette</span>
              <Link to="/search" className="text-orange-500 hover:underline">
                Advanced filters →
              </Link>
            </div>
          </form>
        </div>

        {/* Stats row */}
        <div className="mt-6 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
          {[
            { label: 'Topics', value: content.topics.length, to: '/topics', icon: BookOpen },
            { label: 'Projects', value: content.projects.length, to: '/projects', icon: FolderGit2 },
            { label: 'Syntax Entries', value: content.syntax.length, to: '/syntax', icon: Code2 },
            { label: 'Comparisons', value: content.comparisons.length, to: '/comparisons', icon: GitCompare },
            { label: 'Error Recipes', value: content.errors.length, to: '/errors', icon: AlertTriangle },
            { label: 'Understood', value: `${understoodCount}/${content.topics.length}`, to: '/topics', icon: Layers },
          ].map((stat) => (
            <Link
              key={stat.label}
              to={stat.to}
              className="group rounded-xl border border-slate-200 bg-white/80 p-3.5 transition hover:border-orange-500/40 dark:border-slate-800 dark:bg-slate-900/60"
            >
              <div className="flex items-center justify-between text-slate-500 dark:text-slate-400">
                <span className="text-xs font-medium">{stat.label}</span>
                <stat.icon className="h-4 w-4 text-orange-500 transition group-hover:scale-110" />
              </div>
              <div className="mt-1 text-xl font-bold text-slate-900 dark:text-white">{stat.value}</div>
            </Link>
          ))}
        </div>
      </section>

      {/* Quick Developer Shortcuts */}
      <section>
        <div className="mb-3 flex items-center justify-between">
          <h2 className="text-base font-semibold text-slate-900 dark:text-white">How Do I...? Quick Shortcuts</h2>
          <Link to="/syntax" className="text-xs font-medium text-orange-500 hover:underline">
            All syntax templates →
          </Link>
        </div>
        <div className="grid gap-2.5 sm:grid-cols-2 lg:grid-cols-4">
          {content.patterns.quickShortcuts.map((sc) => {
            const targetUrl =
              sc.targetType === 'topic' ? `/topics/${sc.targetId}` : `/syntax#${sc.targetId}`;
            return (
              <Link
                key={sc.id}
                to={targetUrl}
                className="group flex items-center justify-between rounded-xl border border-slate-200 bg-white p-3.5 transition hover:border-orange-500/50 hover:shadow-xs dark:border-slate-800 dark:bg-[#0f1523]"
              >
                <div className="min-w-0 pr-2">
                  <Badge variant="accent">{sc.badge}</Badge>
                  <div className="mt-1.5 text-sm font-medium text-slate-800 group-hover:text-orange-600 dark:text-slate-200 dark:group-hover:text-orange-300">
                    {sc.question}
                  </div>
                </div>
                <ArrowRight className="h-4 w-4 shrink-0 text-slate-400 transition group-hover:translate-x-0.5 group-hover:text-orange-500" />
              </Link>
            );
          })}
        </div>
      </section>

      {/* Recent, Bookmarked, Frequently Accessed */}
      <div className="grid gap-6 lg:grid-cols-3">
        {/* Recently Viewed */}
        <section className="min-w-0 rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="mb-3 flex items-center justify-between">
            <h2 className="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
              <Clock className="h-4 w-4 text-orange-500" />
              Recently Viewed
            </h2>
            <Link to="/recent" className="text-xs text-orange-500 hover:underline">
              History
            </Link>
          </div>
          {pkm.recentlyViewed.length === 0 ? (
            <p className="text-xs leading-relaxed text-slate-500">
              Open any topic, project, or comparison to track your active working set here.
            </p>
          ) : (
            <ul className="space-y-2">
              {pkm.recentlyViewed.slice(0, 5).map((item) => (
                <li key={`${item.kind}-${item.id}`} className="min-w-0">
                  <Link
                    to={item.url}
                    className="flex min-w-0 items-center justify-between gap-2 rounded-lg px-2.5 py-2 text-xs hover:bg-slate-100 dark:hover:bg-slate-800/70"
                  >
                    <span className="min-w-0 flex-1 truncate font-medium text-slate-700 dark:text-slate-200">
                      {item.title}
                    </span>
                    <Badge>{item.kind}</Badge>
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </section>

        {/* Bookmarked Topics */}
        <section className="min-w-0 rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="mb-3 flex items-center justify-between">
            <h2 className="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
              <Bookmark className="h-4 w-4 text-orange-500" />
              Bookmarked Topics
            </h2>
            <Link to="/bookmarks" className="text-xs text-orange-500 hover:underline">
              Manage ({bookmarkedTopics.length})
            </Link>
          </div>
          {bookmarkedTopics.length === 0 ? (
            <p className="text-xs leading-relaxed text-slate-500">
              Click the Bookmark button on any topic page to pin critical references for fast access.
            </p>
          ) : (
            <ul className="space-y-2">
              {bookmarkedTopics.slice(0, 5).map((t) => (
                <li key={t.id} className="min-w-0">
                  <Link
                    to={`/topics/${t.id}`}
                    className="flex min-w-0 items-center justify-between gap-2 rounded-lg px-2.5 py-2 text-xs hover:bg-slate-100 dark:hover:bg-slate-800/70"
                  >
                    <span className="min-w-0 flex-1 truncate font-medium text-slate-700 dark:text-slate-200">
                      {t.title}
                    </span>
                    <DifficultyBadge difficulty={t.difficulty} />
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </section>

        {/* Frequently Accessed / Core References */}
        <section className="min-w-0 rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="mb-3 flex items-center justify-between">
            <h2 className="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
              <BookOpen className="h-4 w-4 text-orange-500" />
              Core References
            </h2>
            <Link to="/topics" className="text-xs text-orange-500 hover:underline">
              Browse all
            </Link>
          </div>
          <ul className="space-y-2">
            {frequentlyAccessed.map((t) => (
              <li key={t.id} className="min-w-0">
                <Link
                  to={`/topics/${t.id}`}
                  className="flex min-w-0 items-center justify-between gap-2 rounded-lg px-2.5 py-2 text-xs hover:bg-slate-100 dark:hover:bg-slate-800/70"
                >
                  <span className="min-w-0 flex-1 truncate font-medium text-slate-700 dark:text-slate-200">
                    {t.title}
                  </span>
                  <DifficultyBadge difficulty={t.difficulty} />
                </Link>
              </li>
            ))}
          </ul>
        </section>
      </div>

      {/* Topic Categories */}
      <section>
        <div className="mb-3 flex items-center justify-between">
          <h2 className="text-base font-semibold text-slate-900 dark:text-white">Topic Categories</h2>
          <Link to="/topics" className="text-xs font-medium text-orange-500 hover:underline">
            All {content.topics.length} topics →
          </Link>
        </div>
        <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
          {content.categories.map((cat) => {
            const count = content.topics.filter((t) => t.category === cat.id).length;
            return (
              <Link
                key={cat.id}
                to={`/category/${cat.id}`}
                className="group rounded-xl border border-slate-200 bg-white p-4 transition hover:border-orange-500/50 dark:border-slate-800 dark:bg-[#0f1523]"
              >
                <div className="flex items-center justify-between">
                  <h3 className="text-sm font-semibold text-slate-900 group-hover:text-orange-600 dark:text-white dark:group-hover:text-orange-300">
                    {cat.title}
                  </h3>
                  <Badge>{count} topics</Badge>
                </div>
                <p className="mt-1.5 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
                  {cat.description}
                </p>
              </Link>
            );
          })}
        </div>
      </section>

      {/* Common Patterns + Quick Syntax + Recently Added */}
      <div className="grid gap-6 lg:grid-cols-2">
        <section className="min-w-0 rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
            <h2 className="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
              <Terminal className="h-4 w-4 shrink-0 text-orange-500" />
              Common Production Rust Patterns
            </h2>
            <Link to="/snippets" className="shrink-0 text-xs text-orange-500 hover:underline">
              Snippets library →
            </Link>
          </div>
          <div className="grid gap-2.5 sm:grid-cols-2">
            {content.patterns.commonPatterns.map((pat) => (
              <Link
                key={pat.id}
                to={`/snippets#${pat.snippetId}`}
                className="min-w-0 rounded-lg border border-slate-200 bg-slate-50/70 p-3 transition hover:border-orange-500/40 dark:border-slate-800 dark:bg-slate-900/50"
              >
                <div className="text-xs font-semibold text-slate-900 dark:text-slate-100">{pat.title}</div>
                <p className="mt-1 text-[11px] leading-relaxed text-slate-500 dark:text-slate-400">{pat.summary}</p>
              </Link>
            ))}
          </div>
        </section>

        <section className="min-w-0 space-y-4">
          <div className="rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
              <h2 className="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
                <Code2 className="h-4 w-4 shrink-0 text-orange-500" />
                Quick Syntax Reference Groups
              </h2>
              <Link to="/syntax" className="shrink-0 text-xs text-orange-500 hover:underline">
                Open cheat sheet →
              </Link>
            </div>
            <div className="flex flex-wrap gap-2">
              {syntaxGroups.map((group) => (
                <Link
                  key={group}
                  to={`/syntax?group=${encodeURIComponent(group)}`}
                  className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700 transition hover:border-orange-500/50 hover:text-orange-600 dark:border-slate-800 dark:bg-slate-900 dark:text-slate-300 dark:hover:text-orange-300"
                >
                  {group}
                </Link>
              ))}
            </div>
          </div>

          <div className="rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
            <div className="mb-3 flex items-center justify-between">
              <h2 className="text-sm font-semibold text-slate-900 dark:text-white">Recently Added Content</h2>
              <Link to="/studio" className="text-xs text-orange-500 hover:underline">
                + Add topic
              </Link>
            </div>
            <div className="space-y-1.5">
              {recentAddedTopics.map((t) => (
                <Link
                  key={t.id}
                  to={`/topics/${t.id}`}
                  className="flex items-center justify-between rounded-md px-2 py-1.5 text-xs hover:bg-slate-100 dark:hover:bg-slate-800/70"
                >
                  <span className="truncate font-medium text-slate-700 dark:text-slate-200">{t.title}</span>
                  <span className="ml-2 shrink-0 text-[11px] text-slate-400">
                    {t.isCustom ? 'Custom' : t.lastUpdated}
                  </span>
                </Link>
              ))}
            </div>
          </div>
        </section>
      </div>
    </div>
  );
}
