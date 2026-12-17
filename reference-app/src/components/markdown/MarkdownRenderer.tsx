import React from 'react';
import { Link } from 'react-router-dom';
import { Lexer, type Token, type Tokens } from 'marked';
import { CodeBlock } from '@/components/code/CodeBlock';
import { slugifyHeading } from '@/lib/contentLoader';

function renderInlineTokens(tokens: Token[] | undefined, keyPrefix: string): React.ReactNode {
  if (!tokens) return null;
  return tokens.map((tok, idx) => {
    const key = `${keyPrefix}-${idx}`;
    switch (tok.type) {
      case 'text': {
        const t = tok as Tokens.Text;
        return t.tokens ? (
          <React.Fragment key={key}>{renderInlineTokens(t.tokens, key)}</React.Fragment>
        ) : (
          <React.Fragment key={key}>{t.text}</React.Fragment>
        );
      }
      case 'strong': {
        const t = tok as Tokens.Strong;
        return (
          <strong key={key} className="font-semibold text-slate-900 dark:text-white">
            {renderInlineTokens(t.tokens, key)}
          </strong>
        );
      }
      case 'em': {
        const t = tok as Tokens.Em;
        return (
          <em key={key} className="italic">
            {renderInlineTokens(t.tokens, key)}
          </em>
        );
      }
      case 'codespan': {
        const t = tok as Tokens.Codespan;
        return (
          <code
            key={key}
            className="rounded border border-slate-200 bg-slate-100 px-1.5 py-0.5 font-mono text-[0.85em] text-orange-700 dark:border-slate-700/80 dark:bg-slate-800/80 dark:text-orange-300"
          >
            {t.text}
          </code>
        );
      }
      case 'link': {
        const t = tok as Tokens.Link;
        if (t.href.startsWith('/')) {
          return (
            <Link
              key={key}
              to={t.href}
              className="font-medium text-orange-600 underline decoration-orange-500/40 underline-offset-2 hover:text-orange-500 dark:text-orange-400"
            >
              {renderInlineTokens(t.tokens, key)}
            </Link>
          );
        }
        return (
          <a
            key={key}
            href={t.href}
            target="_blank"
            rel="noreferrer"
            className="font-medium text-sky-600 underline decoration-sky-500/40 underline-offset-2 hover:text-sky-500 dark:text-sky-400"
          >
            {renderInlineTokens(t.tokens, key)}
          </a>
        );
      }
      case 'br':
        return <br key={key} />;
      default:
        return <React.Fragment key={key}>{'raw' in tok ? tok.raw : ''}</React.Fragment>;
    }
  });
}

function renderBlockTokens(tokens: Token[], keyPrefix: string): React.ReactNode {
  return tokens.map((tok, idx) => {
    const key = `${keyPrefix}-${idx}`;
    switch (tok.type) {
      case 'space':
        return null;
      case 'heading': {
        const t = tok as Tokens.Heading;
        const id = slugifyHeading(t.text);
        if (t.depth === 1) {
          return (
            <h1 key={key} id={id} className="mt-6 mb-3 text-2xl font-bold tracking-tight text-slate-900 dark:text-white">
              {renderInlineTokens(t.tokens, key)}
            </h1>
          );
        }
        if (t.depth === 2) {
          return (
            <h2
              key={key}
              id={id}
              className="mt-8 mb-3 scroll-mt-20 border-b border-slate-200 pb-2 text-lg font-semibold tracking-tight text-slate-900 dark:border-slate-800 dark:text-slate-100"
            >
              {renderInlineTokens(t.tokens, key)}
            </h2>
          );
        }
        const isRepoBadge = t.text.includes('[Repository Excerpt]');
        const isRefBadge = t.text.includes('[General Reference');
        return (
          <h3 key={key} id={id} className="mt-5 mb-2 scroll-mt-20 flex flex-wrap items-center gap-2 text-sm font-semibold text-slate-800 dark:text-slate-200">
            {isRepoBadge ? (
              <span className="rounded bg-emerald-500/15 px-2 py-0.5 text-[11px] font-semibold uppercase tracking-wide text-emerald-700 dark:text-emerald-300">
                Repository Excerpt
              </span>
            ) : isRefBadge ? (
              <span className="rounded bg-sky-500/15 px-2 py-0.5 text-[11px] font-semibold uppercase tracking-wide text-sky-700 dark:text-sky-300">
                General Reference
              </span>
            ) : null}
            <span>
              {t.text.replace('[Repository Excerpt]', '').replace('[General Reference / Production Idiom]', '').trim()}
            </span>
          </h3>
        );
      }
      case 'paragraph': {
        const t = tok as Tokens.Paragraph;
        return (
          <p key={key} className="my-2.5 text-[15px] leading-7 text-slate-700 dark:text-slate-300">
            {renderInlineTokens(t.tokens, key)}
          </p>
        );
      }
      case 'text': {
        const t = tok as Tokens.Text;
        return (
          <span key={key}>
            {t.tokens ? renderInlineTokens(t.tokens, key) : t.text}
          </span>
        );
      }
      case 'code': {
        const t = tok as Tokens.Code;
        return <CodeBlock key={key} code={t.text} language={t.lang || 'rust'} />;
      }
      case 'list': {
        const t = tok as Tokens.List;
        const Tag = t.ordered ? 'ol' : 'ul';
        return (
          <Tag
            key={key}
            className={`my-3 space-y-1.5 pl-5 text-[15px] leading-7 text-slate-700 dark:text-slate-300 ${
              t.ordered ? 'list-decimal' : 'list-disc'
            }`}
          >
            {t.items.map((item, itemIdx) => (
              <li key={`${key}-li-${itemIdx}`} className="pl-1">
                {renderBlockTokens(item.tokens, `${key}-li-${itemIdx}`)}
              </li>
            ))}
          </Tag>
        );
      }
      case 'blockquote': {
        const t = tok as Tokens.Blockquote;
        return (
          <blockquote
            key={key}
            className="my-4 rounded-r-lg border-l-4 border-orange-500 bg-orange-500/5 px-4 py-2 text-slate-700 dark:text-slate-300"
          >
            {renderBlockTokens(t.tokens, key)}
          </blockquote>
        );
      }
      case 'table': {
        const t = tok as Tokens.Table;
        return (
          <div key={key} className="my-4 overflow-x-auto rounded-lg border border-slate-200 dark:border-slate-800">
            <table className="w-full border-collapse text-left text-sm">
              <thead className="bg-slate-100 text-xs uppercase tracking-wider text-slate-600 dark:bg-slate-900 dark:text-slate-400">
                <tr>
                  {t.header.map((cell, ci) => (
                    <th key={`${key}-th-${ci}`} className="border-b border-slate-200 px-3.5 py-2.5 font-semibold dark:border-slate-800">
                      {renderInlineTokens(cell.tokens, `${key}-th-${ci}`)}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody className="divide-y divide-slate-200 dark:divide-slate-800">
                {t.rows.map((row, ri) => (
                  <tr key={`${key}-tr-${ri}`} className="hover:bg-slate-50 dark:hover:bg-slate-900/50">
                    {row.map((cell, ci) => (
                      <td key={`${key}-td-${ri}-${ci}`} className="px-3.5 py-2.5 text-slate-700 dark:text-slate-300">
                        {renderInlineTokens(cell.tokens, `${key}-td-${ri}-${ci}`)}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        );
      }
      case 'hr':
        return <hr key={key} className="my-6 border-slate-200 dark:border-slate-800" />;
      default:
        return null;
    }
  });
}

export function MarkdownRenderer({ markdown }: { markdown: string }) {
  const tokens = Lexer.lex(markdown, { gfm: true });
  return <div className="rustvault-prose">{renderBlockTokens(tokens, 'md')}</div>;
}
