import { useEffect, useState } from 'react';
import { Link, useParams } from 'react-router-dom';
import { ArrowLeft, CheckCircle2, GitCompare, Search, ShieldAlert } from 'lucide-react';
import { CodeBlock } from '@/components/code/CodeBlock';
import { Badge } from '@/components/ui/Badge';
import { InlineText } from '@/components/ui/InlineText';
import { useVault } from '@/context/VaultContext';

export function ComparisonsPage() {
  const { comparisonId } = useParams<{ comparisonId?: string }>();
  const { content, recordRecentView } = useVault();
  const [filter, setFilter] = useState('');

  const active = comparisonId ? content.comparisons.find((c) => c.id === comparisonId) : undefined;

  useEffect(() => {
    if (active) {
      recordRecentView({
        kind: 'comparison',
        id: active.id,
        title: active.title,
        url: `/comparisons/${active.id}`,
      });
    }
  }, [active, recordRecentView]);

  if (comparisonId && !active) {
    return (
      <div className="mx-auto max-w-3xl rounded-xl border border-slate-200 bg-white p-8 text-center dark:border-slate-800 dark:bg-[#0f1523]">
        <h1 className="text-xl font-bold">Comparison not found</h1>
        <Link to="/comparisons" className="mt-3 inline-block text-sm text-orange-500 hover:underline">
          ← All Comparisons
        </Link>
      </div>
    );
  }

  if (active) {
    return (
      <div className="mx-auto max-w-5xl space-y-6">
        <Link
          to="/comparisons"
          className="inline-flex items-center gap-1.5 text-xs font-medium text-slate-500 hover:text-orange-500"
        >
          <ArrowLeft className="h-3.5 w-3.5" /> All {content.comparisons.length} Comparisons
        </Link>

        <header className="rounded-2xl border border-slate-200 bg-white p-6 dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="flex flex-wrap items-center gap-2">
            <Badge variant="accent">
              <GitCompare className="h-3 w-3" /> Comparison
            </Badge>
            <Badge>{active.leftLabel}</Badge>
            <span className="text-xs text-slate-400">vs</span>
            <Badge>{active.rightLabel}</Badge>
            {active.thirdLabel ? (
              <>
                <span className="text-xs text-slate-400">vs</span>
                <Badge>{active.thirdLabel}</Badge>
              </>
            ) : null}
          </div>
          <h1 className="mt-2 text-2xl font-bold text-slate-900 dark:text-white">{active.title}</h1>
          <p className="mt-1.5 text-sm text-slate-600 dark:text-slate-300"><InlineText text={active.definition} /></p>
        </header>

        {/* Key Differences Table */}
        <section className="overflow-hidden rounded-xl border border-slate-200 bg-white dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="border-b border-slate-200 px-5 py-3 text-sm font-semibold text-slate-900 dark:border-slate-800 dark:text-white">
            Key Differences
          </div>
          <div className="overflow-x-auto">
            <table className="w-full text-left text-xs sm:text-sm">
              <thead className="bg-slate-50 text-xs uppercase tracking-wider text-slate-500 dark:bg-slate-900 dark:text-slate-400">
                <tr>
                  <th className="px-4 py-3 font-semibold">Aspect</th>
                  <th className="px-4 py-3 font-semibold text-orange-600 dark:text-orange-300">{active.leftLabel}</th>
                  <th className="px-4 py-3 font-semibold text-sky-600 dark:text-sky-300">{active.rightLabel}</th>
                  {active.thirdLabel ? (
                    <th className="px-4 py-3 font-semibold text-emerald-600 dark:text-emerald-300">
                      {active.thirdLabel}
                    </th>
                  ) : null}
                </tr>
              </thead>
              <tbody className="divide-y divide-slate-200 dark:divide-slate-800">
                {active.comparisonTable.map((row) => (
                  <tr key={row.aspect} className="hover:bg-slate-50 dark:hover:bg-slate-900/40">
                    <td className="px-4 py-3 font-medium text-slate-900 dark:text-slate-100"><InlineText text={row.aspect} /></td>
                    <td className="px-4 py-3 text-slate-700 dark:text-slate-300"><InlineText text={row.left} /></td>
                    <td className="px-4 py-3 text-slate-700 dark:text-slate-300"><InlineText text={row.right} /></td>
                    {active.thirdLabel ? (
                      <td className="px-4 py-3 text-slate-700 dark:text-slate-300">
                        <InlineText text={row.third ?? '—'} />
                      </td>
                    ) : null}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>

        <section className="rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
          <h2 className="text-sm font-semibold text-slate-900 dark:text-white">Syntax Examples</h2>
          <CodeBlock code={active.syntaxExamples} language="rust" label={active.title} />
        </section>

        <div className="grid gap-4 md:grid-cols-2">
          <div className="rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
            <h2 className="text-sm font-semibold text-slate-900 dark:text-white">Memory & Ownership Implications</h2>
            <p className="mt-1.5 text-xs leading-6 text-slate-600 dark:text-slate-300">
              <InlineText text={active.memoryAndOwnership} />
            </p>
          </div>
          <div className="rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
            <h2 className="text-sm font-semibold text-slate-900 dark:text-white">Performance Considerations</h2>
            <p className="mt-1.5 text-xs leading-6 text-slate-600 dark:text-slate-300">
              <InlineText text={active.performanceConsiderations} />
            </p>
          </div>
          <div className="rounded-xl border border-emerald-500/30 bg-emerald-500/5 p-4">
            <h2 className="flex items-center gap-1.5 text-sm font-semibold text-emerald-700 dark:text-emerald-300">
              <CheckCircle2 className="h-4 w-4" /> Recommended Usage
            </h2>
            <p className="mt-1.5 text-xs leading-6 text-slate-700 dark:text-slate-300">
              <InlineText text={active.recommendedUsage} />
            </p>
          </div>
          <div className="rounded-xl border border-rose-500/30 bg-rose-500/5 p-4">
            <h2 className="flex items-center gap-1.5 text-sm font-semibold text-rose-700 dark:text-rose-300">
              <ShieldAlert className="h-4 w-4" /> Common Mistakes
            </h2>
            <p className="mt-1.5 text-xs leading-6 text-slate-700 dark:text-slate-300">
              <InlineText text={active.commonMistakes} />
            </p>
          </div>
        </div>

        <section className="rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
          <h2 className="text-sm font-semibold text-slate-900 dark:text-white">Practical Example</h2>
          <CodeBlock code={active.practicalExample} language="rust" label="Practical usage" />
          <div className="mt-3 flex flex-wrap gap-2">
            {active.relatedTopics.map((tid) => {
              const t = content.topics.find((x) => x.id === tid);
              return (
                <Link
                  key={tid}
                  to={`/topics/${tid}`}
                  className="rounded-md bg-orange-500/10 px-2.5 py-1 text-xs font-medium text-orange-600 hover:underline dark:text-orange-300"
                >
                  {t?.title ?? tid}
                </Link>
              );
            })}
          </div>
        </section>
      </div>
    );
  }

  const q = filter.trim().toLowerCase();
  const visible = content.comparisons.filter(
    (c) =>
      !q ||
      c.title.toLowerCase().includes(q) ||
      c.summary.toLowerCase().includes(q) ||
      c.tags.some((t) => t.toLowerCase().includes(q)),
  );

  return (
    <div className="mx-auto max-w-6xl space-y-6">
      <div className="flex flex-col justify-between gap-4 border-b border-slate-200 pb-4 sm:flex-row sm:items-end dark:border-slate-800">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">Comparison Center</h1>
          <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
            Side-by-side trade-offs across {content.comparisons.length} essential Rust concept pairs and triplets.
          </p>
        </div>

        <div className="flex items-center gap-2 rounded-lg border border-slate-200 bg-white px-3 py-1.5 dark:border-slate-700 dark:bg-[#0f1523]">
          <Search className="h-4 w-4 text-orange-500" />
          <input
            type="text"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            placeholder="Filter comparisons (String, Arc, Mutex)..."
            className="w-56 bg-transparent text-xs outline-none"
          />
        </div>
      </div>

      <div className="grid gap-3 md:grid-cols-2 lg:grid-cols-3">
        {visible.map((c) => (
          <Link
            key={c.id}
            to={`/comparisons/${c.id}`}
            className="group rounded-xl border border-slate-200 bg-white p-4 transition hover:border-orange-500/50 dark:border-slate-800 dark:bg-[#0f1523]"
          >
            <div className="flex items-center justify-between gap-2">
              <h2 className="text-base font-semibold text-slate-900 group-hover:text-orange-600 dark:text-white dark:group-hover:text-orange-300">
                {c.title}
              </h2>
              <GitCompare className="h-4 w-4 shrink-0 text-orange-500" />
            </div>
            <p className="mt-1.5 text-xs leading-relaxed text-slate-600 dark:text-slate-400">{c.summary}</p>
            <div className="mt-3 flex flex-wrap gap-1">
              {c.tags.slice(0, 4).map((tag) => (
                <span
                  key={tag}
                  className="rounded bg-slate-100 px-1.5 py-0.5 font-mono text-[10px] text-slate-500 dark:bg-slate-800 dark:text-slate-400"
                >
                  {tag}
                </span>
              ))}
            </div>
          </Link>
        ))}
      </div>
    </div>
  );
}
