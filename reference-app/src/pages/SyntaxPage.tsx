import { useMemo, useState } from 'react';
import { Link, useSearchParams } from 'react-router-dom';
import { AlertCircle, ArrowUpRight, Search } from 'lucide-react';
import { CodeBlock } from '@/components/code/CodeBlock';
import { Badge } from '@/components/ui/Badge';
import { InlineText } from '@/components/ui/InlineText';
import { useVault } from '@/context/VaultContext';

export function SyntaxPage() {
  const [searchParams, setSearchParams] = useSearchParams();
  const initialGroup = searchParams.get('group') ?? 'All';
  const [selectedGroup, setSelectedGroup] = useState(initialGroup);
  const [filterText, setFilterText] = useState('');

  const { content } = useVault();

  const groups = useMemo(
    () => ['All', ...Array.from(new Set(content.syntax.map((s) => s.group)))],
    [content.syntax],
  );

  const filtered = useMemo(() => {
    const q = filterText.trim().toLowerCase();
    return content.syntax.filter((s) => {
      if (selectedGroup !== 'All' && s.group !== selectedGroup) return false;
      if (!q) return true;
      return (
        s.title.toLowerCase().includes(q) ||
        s.minimalTemplate.toLowerCase().includes(q) ||
        s.explanation.toLowerCase().includes(q) ||
        s.tags.some((t) => t.toLowerCase().includes(q))
      );
    });
  }, [content.syntax, selectedGroup, filterText]);

  const handleGroup = (grp: string) => {
    setSelectedGroup(grp);
    if (grp === 'All') setSearchParams({});
    else setSearchParams({ group: grp });
  };

  return (
    <div className="mx-auto max-w-6xl space-y-6">
      <div className="flex flex-col justify-between gap-4 border-b border-slate-200 pb-4 md:flex-row md:items-end dark:border-slate-800">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">
            Rust Syntax Reference
          </h1>
          <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
            {content.syntax.length} quick-lookup syntax templates with realistic examples, explanations, and common
            mistakes.
          </p>
        </div>

        <div className="flex items-center gap-2 rounded-lg border border-slate-200 bg-white px-3 py-1.5 dark:border-slate-700 dark:bg-[#0f1523]">
          <Search className="h-4 w-4 text-orange-500" />
          <input
            type="text"
            value={filterText}
            onChange={(e) => setFilterText(e.target.value)}
            placeholder="Filter syntax (e.g., where, dyn, sqlx)..."
            className="w-56 bg-transparent text-xs text-slate-900 placeholder-slate-400 outline-none dark:text-white"
          />
        </div>
      </div>

      {/* Group pills */}
      <div className="flex flex-wrap gap-2">
        {groups.map((g) => (
          <button
            key={g}
            type="button"
            onClick={() => handleGroup(g)}
            className={`rounded-lg border px-3 py-1.5 text-xs font-medium transition ${
              selectedGroup === g
                ? 'border-orange-500 bg-orange-500/15 text-orange-700 dark:text-orange-300'
                : 'border-slate-200 bg-white text-slate-600 hover:border-orange-500/40 dark:border-slate-800 dark:bg-[#0f1523] dark:text-slate-300'
            }`}
          >
            {g}
          </button>
        ))}
      </div>

      {/* Syntax Cards */}
      <div className="grid gap-5 lg:grid-cols-2">
        {filtered.map((entry) => (
          <section
            key={entry.id}
            id={entry.id}
            className="flex flex-col justify-between rounded-xl border border-slate-200 bg-white p-5 shadow-2xs dark:border-slate-800 dark:bg-[#0f1523]"
          >
            <div className="space-y-3">
              <div className="flex items-start justify-between gap-2">
                <div>
                  <Badge variant="accent">{entry.group}</Badge>
                  <h2 className="mt-1.5 text-base font-semibold text-slate-900 dark:text-white">{entry.title}</h2>
                </div>
                <Link
                  to={`/topics/${entry.topicId}`}
                  className="inline-flex shrink-0 items-center gap-1 rounded-md border border-slate-200 px-2 py-1 text-[11px] font-medium text-orange-600 hover:border-orange-500/50 dark:border-slate-700 dark:text-orange-300"
                >
                  Deep Guide <ArrowUpRight className="h-3 w-3" />
                </Link>
              </div>

              <div>
                <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-400">
                  Minimal Template
                </div>
                <CodeBlock code={entry.minimalTemplate} language="rust" compact label="Template" />
              </div>

              <div>
                <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-400">
                  Realistic Example
                </div>
                <CodeBlock
                  code={entry.example}
                  language="rust"
                  compact
                  label={entry.sourceProject ?? 'Reference example'}
                />
              </div>

              <p className="text-xs leading-relaxed text-slate-600 dark:text-slate-300">
                <InlineText text={entry.explanation} />
              </p>

              <div className="flex items-start gap-2 rounded-lg border border-rose-500/20 bg-rose-500/5 p-2.5 text-xs text-rose-800 dark:text-rose-200">
                <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-rose-500" />
                <div>
                  <span className="font-semibold">Common Mistake: </span>
                  <InlineText text={entry.commonMistake} />
                </div>
              </div>
            </div>

            <div className="mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-3 text-[11px] dark:border-slate-800">
              <div className="flex flex-wrap gap-1">
                {entry.tags.map((tag) => (
                  <span
                    key={tag}
                    className="rounded bg-slate-100 px-1.5 py-0.5 font-mono text-slate-500 dark:bg-slate-800 dark:text-slate-400"
                  >
                    {tag}
                  </span>
                ))}
              </div>
              {entry.sourceProject ? (
                <Link to={`/projects/${entry.sourceProject}`} className="font-mono text-sky-500 hover:underline">
                  {entry.sourceProject}
                </Link>
              ) : null}
            </div>
          </section>
        ))}
      </div>
    </div>
  );
}
