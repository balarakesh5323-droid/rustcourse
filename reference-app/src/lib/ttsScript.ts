import type { TopicEntry } from '@/types/content';

export interface TtsSectionOption {
  id: string;
  label: string;
  text: string;
}

const MAX_SPOKEN_CHARS = 1200;

/**
 * Strip Markdown formatting, fenced code blocks, tables, and callout tokens
 * into natural spoken prose suitable for Qwen3-TTS narration.
 */
export function markdownToSpokenText(markdown: string): string {
  const withoutCodeBlocks = markdown.replace(/```[\s\S]*?```/g, ' See the code example in this section. ');
  const withoutImages = withoutCodeBlocks.replace(/!\[[^\]]*\]\([^)]*\)/g, '');
  const withoutLinks = withoutImages.replace(/\[([^\]]+)\]\([^)]*\)/g, '$1');
  const withoutCallouts = withoutLinks.replace(/^>\s*\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*/gim, '$1: ');
  const withoutBlockquotes = withoutCallouts.replace(/^>\s?/gm, '');
  const withoutTables = withoutBlockquotes
    .replace(/^\|[\s:-]+\|.*$/gm, '')
    .replace(/\|/g, ', ');
  const withoutInlineCode = withoutTables
    .replace(/`([^`]+)`/g, (_match, inner: string) =>
      inner
        .replace(/&mut\s+/g, 'mutable reference to ')
        .replace(/&str/g, 'string slice')
        .replace(/&/g, 'reference to ')
        .replace(/::/g, ' ')
        .replace(/<[^>]+>/g, '')
        .replace(/[{}()[\];]/g, ' '),
    )
    .replace(/^#{1,6}\s*/gm, '')
    .replace(/\*\*([^*]+)\*\*/g, '$1')
    .replace(/\*([^*]+)\*/g, '$1')
    .replace(/__([^_]+)__/g, '$1')
    .replace(/_([^_]+)_/g, '$1')
    .replace(/^\s*[-*+]\s+/gm, '')
    .replace(/^\s*\d+\.\s+/gm, '')
    .replace(/---+/g, ' ');

  return withoutInlineCode.replace(/\s+/g, ' ').trim();
}

function clampSpokenLength(text: string, maxChars = MAX_SPOKEN_CHARS): string {
  const normalized = text.replace(/\s+/g, ' ').trim();
  if (normalized.length <= maxChars) return normalized;

  const slice = normalized.slice(0, maxChars);
  const lastSentenceEnd = Math.max(slice.lastIndexOf('. '), slice.lastIndexOf('! '), slice.lastIndexOf('? '));
  if (lastSentenceEnd >= Math.floor(maxChars * 0.55)) {
    return slice.slice(0, lastSentenceEnd + 1).trim();
  }
  const lastSpace = slice.lastIndexOf(' ');
  return (lastSpace > 0 ? slice.slice(0, lastSpace) : slice).trim() + '.';
}

interface ParsedMarkdownSection {
  heading: string;
  body: string;
}

function parseLevel2Sections(markdown: string): ParsedMarkdownSection[] {
  const lines = markdown.split(/\r?\n/);
  const sections: ParsedMarkdownSection[] = [];
  let currentHeading: string | null = null;
  let buffer: string[] = [];
  let inFence = false;

  for (const line of lines) {
    if (line.trim().startsWith('```')) {
      inFence = !inFence;
    }
    if (!inFence) {
      const match = /^##\s+(.+?)\s*$/.exec(line);
      if (match && match[1]) {
        if (currentHeading !== null) {
          sections.push({ heading: currentHeading, body: buffer.join('\n').trim() });
        }
        currentHeading = match[1];
        buffer = [];
        continue;
      }
    }
    if (currentHeading !== null) {
      buffer.push(line);
    }
  }

  if (currentHeading !== null) {
    sections.push({ heading: currentHeading, body: buffer.join('\n').trim() });
  }

  return sections;
}

export function buildTopicNarrationOptions(topic: TopicEntry): TtsSectionOption[] {
  const parsedSections = parseLevel2Sections(topic.body);

  const findSectionText = (needle: string): string | null => {
    const found = parsedSections.find((section) =>
      section.heading.toLowerCase().includes(needle.toLowerCase()),
    );
    if (!found) return null;
    const spoken = markdownToSpokenText(found.body);
    return spoken.length > 0 ? spoken : null;
  };

  const whatIsIt = findSectionText('what is it');
  const whyProvides = findSectionText('why does rust provide it');
  const whenToUse = findSectionText('when should i use it');

  const summaryParts = [
    `${topic.title}. ${topic.shortDescription}.`,
    whatIsIt ? `What is it? ${whatIsIt}` : '',
    whyProvides ? `Why does Rust provide it? ${whyProvides}` : '',
    !whatIsIt && whenToUse ? `When to use it: ${whenToUse}` : '',
  ].filter(Boolean);

  const options: TtsSectionOption[] = [
    {
      id: 'summary',
      label: 'Quick Spoken Summary (Fastest on CPU)',
      text: clampSpokenLength(summaryParts.join(' '), 320),
    },
  ];

  for (const [index, section] of parsedSections.entries()) {
    const spoken = markdownToSpokenText(section.body);
    if (spoken.length < 25) continue;
    options.push({
      id: `section-${index}`,
      label: section.heading,
      text: clampSpokenLength(`${section.heading}. ${spoken}`, 550),
    });
  }

  return options;
}
