import React from 'react';

export function InlineText({ text }: { text: string }) {
  const parts = text.split(/(`[^`]+`)/g);
  return (
    <>
      {parts.map((part, idx) => {
        if (part.startsWith('`') && part.endsWith('`') && part.length >= 3) {
          return (
            <code
              key={idx}
              className="rounded border border-slate-200 bg-slate-100 px-1 py-0.5 font-mono text-[0.88em] text-orange-700 dark:border-slate-700/80 dark:bg-slate-800/80 dark:text-orange-300"
            >
              {part.slice(1, -1)}
            </code>
          );
        }
        return <React.Fragment key={idx}>{part}</React.Fragment>;
      })}
    </>
  );
}
