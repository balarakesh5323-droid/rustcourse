import { useMemo, useState } from 'react';
import { Link, useParams } from 'react-router-dom';
import { Bookmark, CheckCircle2, RotateCcw } from 'lucide-react';
import { Badge, DifficultyBadge } from '@/components/ui/Badge';
import { InlineText } from '@/components/ui/InlineText';
import { useVault } from '@/context/VaultContext';
import type { Difficulty } from '@/types/content';

export function BrowseTopicsPage() {
  const { categoryId } = useParams<{ categoryId?: string }>();
  const { content, pkm, toggleBookmark } = useVault();
  const [difficulty, setDifficulty] = useState<Difficulty | 'all'>('all');
  const [statusFilter, setStatusFilter] = useState<'all' | 'understood' | 'revision'>('all');

  const activeCategory = categoryId ? content.categories.find((c) => c.id === categoryId) : undefined;

  const filteredTopics = useMemo(() => {
    return content.topics.filter((t) => {
      if (categoryId && t.category !== categoryId) return false;
      if (difficulty !== 'all' && t.difficulty !== difficulty) return false;
      const status = pkm.topicStatuses[t.id] ?? 'none';
      if (statusFilter !== 'all' && status !== statusFilter) return false;
      return true;
    });
  }, [content.topics, categoryId, difficulty, statusFilter, pkm.topicStatuses]);

  return (
    <div className="mx-auto max-w-5xl space-y-6">
      <div className="flex flex-col justify-between gap-4 border-b border-slate-200 pb-4 sm:flex-row sm:items-end dark:border-slate-800">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">
            {activeCategory ? activeCategory.title : 'Browse All Topics'}
          </h1>
          <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
            {activeCategory
              ? activeCategory.description
              : `Structured production-grade guides covering all ${content.topics.length} RustVault topics.`}
          </p>
        </div>

        <div className="flex flex-wrap gap-2">
          <select
            value={difficulty}
            onChange={(e) => setDifficulty(e.target.value as Difficulty | 'all')}
            aria-label="Filter by difficulty"
            className="rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 dark:border-slate-700 dark:bg-[#0f1523] dark:text-slate-200"
          >
            <option value="all">All Difficulties</option>
            <option value="beginner">Beginner</option>
            <option value="intermediate">Intermediate</option>
            <option value="advanced">Advanced</option>
          </select>

          <select
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value as 'all' | 'understood' | 'revision')}
            aria-label="Filter by study status"
            className="rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 dark:border-slate-700 dark:bg-[#0f1523] dark:text-slate-200"
          >
            <option value="all">All Study States</option>
            <option value="understood">Understood</option>
            <option value="revision">Needs Revision</option>
          </select>
        </div>
      </div>

      <div className="grid gap-3 md:grid-cols-2">
        {filteredTopics.map((topic) => {
          const isBookmarked = pkm.bookmarks.includes(topic.id);
          const status = pkm.topicStatuses[topic.id] ?? 'none';
          const catTitle = content.categories.find((c) => c.id === topic.category)?.title ?? topic.category;

          return (
            <div
              key={topic.id}
              className="flex flex-col justify-between rounded-xl border border-slate-200 bg-white p-4 transition hover:border-orange-500/50 dark:border-slate-800 dark:bg-[#0f1523]"
            >
              <div>
                <div className="flex items-start justify-between gap-2">
                  <div className="flex flex-wrap items-center gap-1.5">
                    <DifficultyBadge difficulty={topic.difficulty} />
                    {!activeCategory ? <Badge>{catTitle}</Badge> : null}
                    {status === 'understood' ? (
                      <Badge variant="success">
                        <CheckCircle2 className="h-3 w-3" /> Understood
                      </Badge>
                    ) : status === 'revision' ? (
                      <Badge variant="accent">
                        <RotateCcw className="h-3 w-3" /> Revision
                      </Badge>
                    ) : null}
                  </div>
                  <button
                    type="button"
                    onClick={() => toggleBookmark(topic.id)}
                    className={`rounded p-1 transition ${
                      isBookmarked ? 'text-orange-500' : 'text-slate-400 hover:text-slate-600 dark:hover:text-slate-200'
                    }`}
                    aria-label="Toggle bookmark"
                  >
                    <Bookmark className={`h-4 w-4 ${isBookmarked ? 'fill-current' : ''}`} />
                  </button>
                </div>

                <Link to={`/topics/${topic.id}`} className="mt-2 block">
                  <h2 className="text-base font-semibold text-slate-900 hover:text-orange-600 dark:text-white dark:hover:text-orange-300">
                    {topic.title}
                  </h2>
                  <p className="mt-1 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
                    <InlineText text={topic.shortDescription} />
                  </p>
                </Link>
              </div>

              <div className="mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-3 dark:border-slate-800/80">
                <div className="flex flex-wrap gap-1">
                  {topic.tags.slice(0, 4).map((tag) => (
                    <span
                      key={tag}
                      className="rounded bg-slate-100 px-1.5 py-0.5 font-mono text-[10px] text-slate-500 dark:bg-slate-800 dark:text-slate-400"
                    >
                      {tag}
                    </span>
                  ))}
                </div>
                {topic.projects.length > 0 ? (
                  <Link
                    to={`/projects/${topic.projects[0]}`}
                    className="font-mono text-[11px] text-orange-500 hover:underline"
                  >
                    {topic.projects[0]}
                  </Link>
                ) : null}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
