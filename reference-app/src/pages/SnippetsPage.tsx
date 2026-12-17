import { useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import { Heart, Search } from 'lucide-react';
import { CodeBlock } from '@/components/code/CodeBlock';
import { Badge } from '@/components/ui/Badge';
import { InlineText } from '@/components/ui/InlineText';
import { useVault } from '@/context/VaultContext';

export function SnippetsPage() {
  const { content, pkm, toggleFavoriteSnippet } = useVault();
  const [selectedCategory, setSelectedCategory] = useState('all');
  const [onlyFavorites, setOnlyFavorites] = useState(false);
  const [filter, setFilter] = useState('');

  const filtered = useMemo(() => {
    const q = filter.trim().toLowerCase();
    return content.snippets.filter((sn) => {
      if (selectedCategory !== 'all' && sn.category !== selectedCategory) return false;
      if (onlyFavorites && !pkm.favoriteSnippets.includes(sn.id)) return false;
      if (!q) return true;
      return (
        sn.title.toLowerCase().includes(q) ||
        sn.description.toLowerCase().includes(q) ||
        sn.code.toLowerCase().includes(q) ||
        sn.tags.some((t) => t.toLowerCase().includes(q))
      );
    });
  }, [content.snippets, selectedCategory, onlyFavorites, filter, pkm.favoriteSnippets]);

  return (
    <div className="mx-auto max-w-6xl space-y-6">
      <div className="flex flex-col justify-between gap-4 border-b border-slate-200 pb-4 lg:flex-row lg:items-end dark:border-slate-800">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">Code Snippets Library</h1>
          <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
            {content.snippets.length} reusable, production-quality Rust templates ready to copy into real projects.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <div className="flex items-center gap-2 rounded-lg border border-slate-200 bg-white px-3 py-1.5 dark:border-slate-700 dark:bg-[#0f1523]">
            <Search className="h-4 w-4 text-orange-500" />
            <input
              type="text"
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              placeholder="Filter snippets..."
              className="w-44 bg-transparent text-xs outline-none"
            />
          </div>

          <select
            value={selectedCategory}
            onChange={(e) => setSelectedCategory(e.target.value)}
            aria-label="Filter snippets by category"
            className="rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs dark:border-slate-700 dark:bg-[#0f1523]"
          >
            <option value="all">All Categories</option>
            {content.categories.map((c) => (
              <option key={c.id} value={c.id}>
                {c.title}
              </option>
            ))}
          </select>

          <button
            type="button"
            onClick={() => setOnlyFavorites((v) => !v)}
            className={`inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium ${
              onlyFavorites
                ? 'border-rose-500/40 bg-rose-500/15 text-rose-600 dark:text-rose-300'
                : 'border-slate-200 bg-white text-slate-600 dark:border-slate-700 dark:bg-[#0f1523] dark:text-slate-300'
            }`}
          >
            <Heart className={`h-3.5 w-3.5 ${onlyFavorites ? 'fill-current' : ''}`} />
            Favorites ({pkm.favoriteSnippets.length})
          </button>
        </div>
      </div>

      <div className="space-y-5">
        {filtered.map((sn) => {
          const isFav = pkm.favoriteSnippets.includes(sn.id);
          const catTitle = content.categories.find((c) => c.id === sn.category)?.title ?? sn.category;
          return (
            <section
              key={sn.id}
              id={sn.id}
              className="rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]"
            >
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div>
                  <div className="flex flex-wrap items-center gap-2">
                    <Badge variant="accent">{catTitle}</Badge>
                    {sn.sourceProject ? (
                      <Link to={`/projects/${sn.sourceProject}`}>
                        <Badge>{sn.sourceProject}</Badge>
                      </Link>
                    ) : null}
                  </div>
                  <h2 className="mt-1.5 text-lg font-semibold text-slate-900 dark:text-white">{sn.title}</h2>
                  <p className="mt-1 text-xs text-slate-600 dark:text-slate-400">
                    <InlineText text={sn.description} />
                  </p>
                </div>

                <button
                  type="button"
                  onClick={() => toggleFavoriteSnippet(sn.id)}
                  className={`inline-flex items-center gap-1 rounded-lg border px-2.5 py-1 text-xs font-medium transition ${
                    isFav
                      ? 'border-rose-500/40 bg-rose-500/15 text-rose-600 dark:text-rose-300'
                      : 'border-slate-200 text-slate-500 hover:text-rose-500 dark:border-slate-700'
                  }`}
                >
                  <Heart className={`h-3.5 w-3.5 ${isFav ? 'fill-current' : ''}`} />
                  {isFav ? 'Favorited' : 'Favorite'}
                </button>
              </div>

              <CodeBlock code={sn.code} language={sn.language} label={sn.title} />

              <div className="grid gap-3 text-xs sm:grid-cols-2">
                <div>
                  <span className="font-semibold text-slate-500">Explanation: </span>
                  <span className="text-slate-700 dark:text-slate-300">
                    <InlineText text={sn.explanation} />
                  </span>
                </div>
                <div>
                  <span className="font-semibold text-slate-500">When to use: </span>
                  <span className="text-slate-700 dark:text-slate-300">
                    <InlineText text={sn.whenToUse} />
                  </span>
                </div>
              </div>

              <div className="mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-3 dark:border-slate-800">
                <div className="flex flex-wrap gap-1">
                  {sn.tags.map((t) => (
                    <span
                      key={t}
                      className="rounded bg-slate-100 px-1.5 py-0.5 font-mono text-[10px] text-slate-500 dark:bg-slate-800 dark:text-slate-400"
                    >
                      #{t}
                    </span>
                  ))}
                </div>
                <div className="flex flex-wrap gap-2 text-xs">
                  {sn.relatedTopics.map((tid) => {
                    const topic = content.topics.find((t) => t.id === tid);
                    return (
                      <Link key={tid} to={`/topics/${tid}`} className="text-orange-500 hover:underline">
                        {topic?.title ?? tid}
                      </Link>
                    );
                  })}
                </div>
              </div>
            </section>
          );
        })}
      </div>
    </div>
  );
}
