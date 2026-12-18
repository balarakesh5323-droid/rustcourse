import { useEffect, useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router-dom';
import { AlertTriangle, ArrowLeft, CheckCircle2, Search, Sparkles, XCircle } from 'lucide-react';
import { CodeBlock } from '@/components/code/CodeBlock';
import { Badge } from '@/components/ui/Badge';
import { InlineText } from '@/components/ui/InlineText';
import { usePlayground } from '@/context/PlaygroundContext';
import { useVault } from '@/context/VaultContext';

export function ErrorsPage() {
  const { errorId } = useParams<{ errorId?: string }>();
  const { content, pkm, recordRecentView } = useVault();
  const { openSnippetInPlayground } = usePlayground();
  const navigate = useNavigate();
  const [filter, setFilter] = useState('');

  const active = errorId ? content.errors.find((e) => e.id === errorId) : undefined;

  useEffect(() => {
    if (active) {
      recordRecentView({
        kind: 'error',
        id: active.id,
        title: active.code ? `${active.code}: ${active.title}` : active.title,
        url: `/errors/${active.id}`,
      });
    }
  }, [active, recordRecentView]);

  if (errorId && !active) {
    return (
      <div className="mx-auto max-w-3xl rounded-xl border border-slate-200 bg-white p-8 text-center dark:border-slate-800 dark:bg-[#0f1523]">
        <h1 className="text-xl font-bold">Error recipe not found</h1>
        <Link to="/errors" className="mt-3 inline-block text-sm text-orange-500 hover:underline">
          ← Back to Error Cookbook
        </Link>
      </div>
    );
  }

  if (active) {
    return (
      <div className="mx-auto max-w-5xl space-y-6">
        <Link
          to="/errors"
          className="inline-flex items-center gap-1.5 text-xs font-medium text-slate-500 hover:text-orange-500"
        >
          <ArrowLeft className="h-3.5 w-3.5" /> All {content.errors.length} Error Recipes
        </Link>

        <header className="rounded-2xl border border-slate-200 bg-white p-6 dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-2">
              {active.code ? <Badge variant="advanced">{active.code}</Badge> : null}
              <Badge variant="accent">{active.diagnosticLabel}</Badge>
            </div>
            {pkm.preferences.enableOpencode ? (
              <button
                type="button"
                onClick={() => {
                  openSnippetInPlayground({
                    mode: 'debug-review',
                    code: active.incorrectCode,
                    question: `Explain ${active.code ? `${active.code} (${active.title})` : active.title} and how to fix this diagnostic:\n${active.representativeDiagnostic}`,
                  });
                  navigate('/playground');
                }}
                className="inline-flex items-center gap-1.5 rounded-lg border border-orange-500/40 bg-orange-500/10 px-3 py-1.5 text-xs font-medium text-orange-600 transition hover:bg-orange-500/20 dark:text-orange-300"
              >
                <Sparkles className="h-3.5 w-3.5" />
                Ask OpenCode
              </button>
            ) : null}
          </div>
          <h1 className="mt-2 text-2xl font-bold text-slate-900 dark:text-white"><InlineText text={active.title} /></h1>
          <div className="mt-4 grid gap-4 md:grid-cols-2">
            <div>
              <h2 className="text-xs font-semibold uppercase tracking-wider text-slate-400">What Does It Mean?</h2>
              <p className="mt-1 text-sm leading-relaxed text-slate-700 dark:text-slate-300">
                <InlineText text={active.meaning} />
              </p>
            </div>
            <div>
              <h2 className="text-xs font-semibold uppercase tracking-wider text-slate-400">Why Does It Happen?</h2>
              <p className="mt-1 text-sm leading-relaxed text-slate-700 dark:text-slate-300">
                <InlineText text={active.whyItHappens} />
              </p>
            </div>
          </div>
        </header>

        <section className="rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="mb-2 text-xs font-semibold uppercase tracking-wider text-slate-400">
            {active.diagnosticLabel}
          </div>
          <pre className="overflow-x-auto rounded-lg border border-rose-500/30 bg-[#0b101b] p-4 font-mono text-xs leading-relaxed text-rose-300">
            {active.representativeDiagnostic}
          </pre>
        </section>

        <div className="grid gap-4 lg:grid-cols-2">
          <section className="rounded-xl border border-rose-500/30 bg-white p-4 dark:bg-[#0f1523]">
            <h2 className="mb-1 flex items-center gap-1.5 text-sm font-semibold text-rose-600 dark:text-rose-400">
              <XCircle className="h-4 w-4" /> Incorrect Code (Fails / Panics)
            </h2>
            <CodeBlock code={active.incorrectCode} language="rust" compact label="Problematic" />
          </section>

          <section className="rounded-xl border border-emerald-500/30 bg-white p-4 dark:bg-[#0f1523]">
            <h2 className="mb-1 flex items-center gap-1.5 text-sm font-semibold text-emerald-600 dark:text-emerald-400">
              <CheckCircle2 className="h-4 w-4" /> Corrected Code
            </h2>
            <CodeBlock code={active.correctedCode} language="rust" compact label="Fixed" />
          </section>
        </div>

        <section className="rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
          <h2 className="text-sm font-semibold text-slate-900 dark:text-white">Explanation of the Fix</h2>
          <p className="mt-1.5 text-sm leading-relaxed text-slate-700 dark:text-slate-300">
            <InlineText text={active.fixExplanation} />
          </p>
          <div className="mt-4 flex flex-wrap gap-2">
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
  const visible = content.errors.filter(
    (e) =>
      !q ||
      e.title.toLowerCase().includes(q) ||
      (e.code ?? '').toLowerCase().includes(q) ||
      e.meaning.toLowerCase().includes(q) ||
      e.tags.some((t) => t.toLowerCase().includes(q)),
  );

  return (
    <div className="mx-auto max-w-6xl space-y-6">
      <div className="flex flex-col justify-between gap-4 border-b border-slate-200 pb-4 sm:flex-row sm:items-end dark:border-slate-800">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">Error Cookbook</h1>
          <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
            Searchable Rust compiler, async <code>Send</code>, Serde, and Axum error recipes with broken vs fixed code.
          </p>
        </div>

        <div className="flex items-center gap-2 rounded-lg border border-slate-200 bg-white px-3 py-1.5 dark:border-slate-700 dark:bg-[#0f1523]">
          <Search className="h-4 w-4 text-orange-500" />
          <input
            type="text"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            placeholder="Search E0507, Send, Handler, borrow..."
            className="w-56 bg-transparent text-xs outline-none"
          />
        </div>
      </div>

      <div className="grid gap-3 md:grid-cols-2">
        {visible.map((err) => (
          <Link
            key={err.id}
            to={`/errors/${err.id}`}
            className="group rounded-xl border border-slate-200 bg-white p-4 transition hover:border-orange-500/50 dark:border-slate-800 dark:bg-[#0f1523]"
          >
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                {err.code ? <Badge variant="advanced">{err.code}</Badge> : null}
                <AlertTriangle className="h-4 w-4 text-amber-500" />
              </div>
              <span className="text-[11px] text-slate-400">{err.diagnosticLabel}</span>
            </div>
            <h2 className="mt-2 text-base font-semibold text-slate-900 group-hover:text-orange-600 dark:text-white dark:group-hover:text-orange-300">
              <InlineText text={err.title} />
            </h2>
            <p className="mt-1 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
              <InlineText text={err.meaning} />
            </p>
          </Link>
        ))}
      </div>
    </div>
  );
}
