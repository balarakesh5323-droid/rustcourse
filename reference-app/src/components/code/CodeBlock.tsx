import { useEffect, useState } from 'react';
import { useLocation, useNavigate } from 'react-router-dom';
import { Check, Copy, FileCode2, Sparkles } from 'lucide-react';
import { usePlayground } from '@/context/PlaygroundContext';
import { useVault } from '@/context/VaultContext';
import { highlightCode, normalizeLanguage } from '@/lib/shiki';

interface CodeBlockProps {
  code: string;
  language?: string;
  label?: string;
  compact?: boolean;
}

export function CodeBlock({ code, language = 'rust', label, compact = false }: CodeBlockProps) {
  const { pkm } = useVault();
  const { openSnippetInPlayground } = usePlayground();
  const navigate = useNavigate();
  const location = useLocation();
  const [html, setHtml] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  const normalizedLang = normalizeLanguage(language);
  const theme = pkm.preferences.theme;
  const showExplainButton = pkm.preferences.enableOpencode && location.pathname !== '/playground';

  useEffect(() => {
    let active = true;
    highlightCode(code, normalizedLang, theme)
      .then((rendered) => {
        if (active) setHtml(rendered);
      })
      .catch(() => {
        if (active) setHtml(null);
      });
    return () => {
      active = false;
    };
  }, [code, normalizedLang, theme]);

  const handleCopy = async () => {
    let ok = false;
    if (navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
      try {
        await navigator.clipboard.writeText(code);
        ok = true;
      } catch {
        ok = false;
      }
    }
    if (!ok) {
      try {
        const ta = document.createElement('textarea');
        ta.value = code;
        ta.setAttribute('readonly', '');
        ta.style.position = 'fixed';
        ta.style.opacity = '0';
        document.body.appendChild(ta);
        ta.select();
        document.execCommand('copy');
        document.body.removeChild(ta);
      } catch {
        // Ignore fallback copy failure in restricted contexts
      }
    }
    setCopied(true);
    window.setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div className="group relative my-3 overflow-hidden rounded-lg border border-slate-200 bg-slate-50 dark:border-slate-800 dark:bg-[#0b101b]">
      <div className="flex items-center justify-between border-b border-slate-200 bg-slate-100/80 px-3 py-1.5 text-xs dark:border-slate-800 dark:bg-slate-900/70">
        <div className="flex min-w-0 items-center gap-2 text-slate-600 dark:text-slate-400">
          <FileCode2 className="h-3.5 w-3.5 shrink-0 text-orange-500" />
          <span className="font-mono font-medium uppercase tracking-wider text-[11px]">{normalizedLang}</span>
          {label ? <span className="truncate text-slate-500 dark:text-slate-400">• {label}</span> : null}
        </div>
        <div className="flex items-center gap-1.5">
          {showExplainButton ? (
            <button
              type="button"
              onClick={() => {
                openSnippetInPlayground({
                  code,
                  mode: 'explain-syntax',
                  question: label ? `Explain this (${label}).` : '',
                });
                navigate('/playground');
              }}
              aria-label="Explain code in AI Playground"
              className="inline-flex shrink-0 items-center gap-1 rounded px-2 py-0.5 text-[11px] font-medium text-orange-600 transition hover:bg-orange-500/15 dark:text-orange-300"
            >
              <Sparkles className="h-3.5 w-3.5" />
              <span>Explain</span>
            </button>
          ) : null}
          <button
            type="button"
            onClick={handleCopy}
            data-copied={copied ? 'true' : 'false'}
            aria-label="Copy code to clipboard"
            className="inline-flex shrink-0 items-center gap-1.5 rounded px-2 py-0.5 text-[11px] font-medium text-slate-600 transition hover:bg-slate-200/80 hover:text-slate-900 dark:text-slate-300 dark:hover:bg-slate-800 dark:hover:text-white"
          >
            {copied ? (
              <>
                <Check className="h-3.5 w-3.5 text-emerald-500" />
                <span className="text-emerald-600 dark:text-emerald-400">Copied</span>
              </>
            ) : (
              <>
                <Copy className="h-3.5 w-3.5" />
                <span>Copy</span>
              </>
            )}
          </button>
        </div>
      </div>

      <div className={`shiki-wrap ${compact ? 'text-xs' : 'text-sm'}`}>
        {html ? (
          <div dangerouslySetInnerHTML={{ __html: html }} />
        ) : (
          <pre className="overflow-x-auto p-4 font-mono text-[13px] leading-relaxed text-slate-800 dark:text-slate-200">
            <code>{code}</code>
          </pre>
        )}
      </div>
    </div>
  );
}
