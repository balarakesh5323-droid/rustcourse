export type PlaygroundMode =
  | 'explain-syntax'
  | 'explain-method'
  | 'ownership-lifetimes'
  | 'debug-review'
  | 'freeform';

export interface PlaygroundPreset {
  id: PlaygroundMode;
  label: string;
  description: string;
  instruction: string;
  codePlaceholder: string;
  questionPlaceholder: string;
}

export const PLAYGROUND_PRESETS: ReadonlyArray<PlaygroundPreset> = [
  {
    id: 'explain-syntax',
    label: 'Explain Syntax',
    description: 'Break down Rust syntax tokens, generics, lifetimes, or macros step by step.',
    instruction:
      'Explain the syntax of this Rust code clearly for a Rust learner. Break down each syntactic construct, keyword, operator, lifetime, or type annotation and show what it does.',
    codePlaceholder: "fn first_word<'a>(s: &'a str) -> &'a str {\n    s.split_whitespace().next().unwrap_or(\"\")\n}",
    questionPlaceholder: 'Optional: ask about a specific symbol, lifetime, or line...',
  },
  {
    id: 'explain-method',
    label: 'Explain Method',
    description: 'Explain a method signature, self receiver, trait bounds, and return type.',
    instruction:
      'Explain this Rust method or function in detail: cover its receiver (`self`, `&self`, `&mut self`, or associated function), parameters, generic/trait bounds, return type, error/Option handling, and give a concise usage example.',
    codePlaceholder: 'pub fn map<B, F>(self, f: F) -> Option<B>\nwhere\n    F: FnOnce(T) -> B',
    questionPlaceholder: 'Optional: ask when to use it or how it compares to alternatives...',
  },
  {
    id: 'ownership-lifetimes',
    label: 'Ownership & Lifetimes',
    description: 'Trace moves, borrows, mutability rules, and lifetime relationships.',
    instruction:
      'Analyze the ownership, borrowing, and lifetime behavior of this Rust snippet. Explain what moves, what borrows, why the borrow checker accepts or rejects it, and how to fix any lifetime/borrow conflicts.',
    codePlaceholder: 'let mut data = vec![1, 2, 3];\nlet first = &data[0];\ndata.push(4);\nprintln!("{first}");',
    questionPlaceholder: 'Optional: paste the compiler error or ask why a borrow fails...',
  },
  {
    id: 'debug-review',
    label: 'Debug / Review',
    description: 'Diagnose compiler errors, bugs, edge cases, or idiomatic improvements.',
    instruction:
      'Review this Rust code for bugs, compiler errors, panics, or unidiomatic patterns. Explain the root cause and provide a clean corrected version.',
    codePlaceholder: 'fn parse_port(raw: &str) -> u16 {\n    raw.trim().parse().unwrap()\n}',
    questionPlaceholder: 'Optional: describe what goes wrong or paste the rustc diagnostic...',
  },
  {
    id: 'freeform',
    label: 'Freeform',
    description: 'Ask any Rust question with or without a code snippet.',
    instruction:
      'Answer this Rust programming question clearly and accurately with concise runnable examples where helpful.',
    codePlaceholder: '// Optional Rust snippet or method signature...',
    questionPlaceholder: 'Ask anything about Rust syntax, std methods, crates, or idioms...',
  },
];

const PRESET_MAP: Record<PlaygroundMode, PlaygroundPreset> = Object.fromEntries(
  PLAYGROUND_PRESETS.map((preset) => [preset.id, preset]),
) as Record<PlaygroundMode, PlaygroundPreset>;

export function getPlaygroundPreset(mode: PlaygroundMode): PlaygroundPreset {
  return PRESET_MAP[mode];
}

export function canSubmitPlaygroundInput(_mode: PlaygroundMode, code: string, question: string): boolean {
  return code.trim().length > 0 || question.trim().length > 0;
}

export function buildPlaygroundPrompt(input: {
  mode: PlaygroundMode;
  code: string;
  question: string;
}): string {
  const preset = getPlaygroundPreset(input.mode);
  const sections: string[] = [preset.instruction];

  const trimmedCode = input.code.trim();
  if (trimmedCode) {
    sections.push(`\`\`\`rust\n${trimmedCode}\n\`\`\``);
  }

  const trimmedQuestion = input.question.trim();
  if (trimmedQuestion) {
    sections.push(`Question: ${trimmedQuestion}`);
  }

  return sections.join('\n\n');
}
