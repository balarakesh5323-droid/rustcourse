import React from 'react';
import type { Difficulty } from '@/types/content';

export function Badge({
  children,
  variant = 'neutral',
}: {
  children: React.ReactNode;
  variant?: 'neutral' | 'accent' | 'beginner' | 'intermediate' | 'advanced' | 'success';
}) {
  const styles: Record<string, string> = {
    neutral: 'border-slate-200 bg-slate-100 text-slate-700 dark:border-slate-700/80 dark:bg-slate-800/80 dark:text-slate-300',
    accent: 'border-orange-500/30 bg-orange-500/10 text-orange-700 dark:text-orange-300',
    beginner: 'border-emerald-500/30 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300',
    intermediate: 'border-amber-500/30 bg-amber-500/10 text-amber-700 dark:text-amber-300',
    advanced: 'border-rose-500/30 bg-rose-500/10 text-rose-700 dark:text-rose-300',
    success: 'border-sky-500/30 bg-sky-500/10 text-sky-700 dark:text-sky-300',
  };

  return (
    <span
      className={`inline-flex items-center gap-1 rounded-md border px-2 py-0.5 text-[11px] font-medium ${styles[variant] ?? styles.neutral}`}
    >
      {children}
    </span>
  );
}

export function DifficultyBadge({ difficulty }: { difficulty: Difficulty }) {
  return <Badge variant={difficulty}>{difficulty}</Badge>;
}
