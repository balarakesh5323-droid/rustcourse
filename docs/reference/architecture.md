# RustVault Architecture

## 1. Design Goals

1. **Separation of Concerns:** The existing Rust Cargo workspace (`lessons/` + root `Cargo.toml`) remains untouched. `reference-content/` holds all canonical documentation data, and `reference-app/` is a pure TypeScript/React client application that consumes it.
2. **Zero Hardcoded Content:** Categories, topics, syntax entries, comparisons, error recipes, snippets, and projects are loaded dynamically via Vite glob imports (`import.meta.glob`) plus optional user-imported bundles in `localStorage`.
3. **Offline-First After Build:** Shiki (with bundled `rust`, `toml`, `sql`, `bash`, `json` grammars), MiniSearch, React Router, and all reference content bundle into static assets (`dist/`), requiring no backend or network calls at runtime.
4. **Automated Workspace Indexing:** Adding a new Cargo workspace member under `lessons/` and running `npm run index:projects` updates `reference-content/projects/generated-index.json` automatically without touching UI code.

---

## 2. System Overview

```
Rust Workspace (lessons/01..25)
        │
        ▼ (index-projects.mjs via cargo metadata + fs scan)
reference-content/
  ├── categories.json
  ├── topics/*.md
  ├── syntax/*.json
  ├── comparisons/*.json
  ├── errors/*.json
  ├── snippets/*.json
  ├── patterns/*.json
  └── projects/
        ├── generated-index.json
        └── project-guides.json
        │
        ▼ (Vite import.meta.glob + runtime Zod/TS validation)
reference-app/src/
  ├── lib/
  │   ├── contentLoader.ts   # Parses frontmatter + JSON + merges custom local bundles
  │   ├── searchEngine.ts    # MiniSearch index + snippet/highlight extraction
  │   ├── shiki.ts           # Singleton Shiki highlighter (dark/light themes)
  │   ├── storage.ts         # Bookmarks, favorites, notes, status, recent, history
  │   └── validation.ts      # Runtime schema & cross-link validation
  ├── context/
  │   └── VaultContext.tsx   # Content registry, search index, PKM state, theme
  ├── components/
  │   ├── layout/            # 3-pane AppShell, Sidebar, TopBar, TOC
  │   ├── code/              # Shiki CodeBlock with copy, line highlight, language badge
  │   ├── markdown/          # Markdown + GFM table + callout + code block renderer
  │   └── search/            # Ctrl+K CommandPalette
  └── pages/                 # Dashboard, TopicPage, CategoryPage, SyntaxPage, Projects,
                             # Comparisons, Errors, Snippets, SearchPage, PKM pages, ContentStudio
```

---

## 3. Key Architectural Decisions

### ADR-01: File-Based Canonical Content + Vite Glob Bundling
- **Decision:** Store topics as Markdown files with YAML frontmatter and structured entries as JSON files in `reference-content/`, loaded via Vite `import.meta.glob`.
- **Rationale:** Version-controlled, easy to diff and edit in any editor, zero runtime backend required, and works offline from static builds.
- **Trade-off:** Files added directly on disk require Vite HMR (automatic in `npm run dev`) or a rebuild (`npm run build`). For instant browser-side experimentation, the Content Studio validates and saves custom entries into `localStorage` and exports canonical `.md`/`.json` files for committing to `reference-content/`.

### ADR-02: MiniSearch for Local Full-Text Search
- **Decision:** Index every entity type (`topic`, `syntax`, `comparison`, `error`, `snippet`, `project`, `note`) in a unified MiniSearch instance with field boosting (`title^4`, `aliases^3`, `tags^2.5`, `code^1.5`, `body^1`).
- **Rationale:** Sub-millisecond prefix & fuzzy search across hundreds of items and code snippets with zero server dependencies, plus reactive re-indexing when personal notes or custom content change.

### ADR-03: Shiki Singleton Highlighter
- **Decision:** Pre-configure a shared Shiki highlighter instance loading `rust`, `toml`, `sql`, `bash`, `json`, and `yaml` with `github-dark-default` and `github-light-default` themes.
- **Rationale:** Rust lifetimes (`'a`), turbofish (`::<T>`), macros (`println!`), and attributes (`#[derive(...)]`) require TextMate-accurate highlighting rather than naive regex coloring.

### ADR-04: Read-Only Workspace Preservation
- **Decision:** `reference-app/` scripts only read `lessons/` and `Cargo.toml` metadata (`cargo metadata --no-deps --format-version 1`). Source files in `lessons/` are never modified or copied wholesale into `reference-content/`.
- **Rationale:** Preserves the user's learning workspace integrity while keeping line-referenced excerpts accurate.
