# Adding Topics, Projects, and Reference Content

RustVault is completely data-driven. Adding new Rust lessons, topics, syntax templates, comparisons, compiler errors, or code snippets never requires editing React components.

---

## Option A: File-Based Workflow (Canonical Source of Truth)

### 1. Add a New Topic
1. Create `reference-content/topics/<your-topic-id>.md`.
2. Ensure `<your-topic-id>` is kebab-case and unique.
3. Add valid YAML frontmatter matching `docs/reference/content-schema.md`:
   - `category` must match an `id` in `reference-content/categories.json`.
   - `difficulty` must be `beginner`, `intermediate`, or `advanced`.
   - `prerequisites` and `related` must reference existing topic IDs.
4. Write the 16 structured Markdown sections (`## 1. What Is It?` ... `## 16. Official Rust Documentation`).
5. Validate:
   ```powershell
   cd reference-app
   npm run validate:content
   ```

### 2. Add a New Category
1. Open `reference-content/categories.json`.
2. Append a category object with unique `id`, `title`, `description`, `icon`, and `order`.
3. It will immediately appear in the left sidebar, Dashboard, and search filters.

### 3. Add a New Cargo Workspace Project / Lesson
1. Add your new Rust crate under `lessons/26_your_topic/` and register it in the root `Cargo.toml` workspace `members`.
2. Run the automated workspace indexer from `reference-app/`:
   ```powershell
   cd reference-app
   npm run index:projects
   ```
   This runs `cargo metadata --no-deps --format-version 1`, extracts dependencies, target binaries/libs, file tree, and `README.md` summary into `reference-content/projects/generated-index.json`.
3. (Optional) Add curated per-file explanations and concept links in `reference-content/projects/project-guides.json` under key `"26_your_topic"`.

### 4. Add Syntax, Comparisons, Errors, or Snippets
- **Syntax:** Append an entry to the relevant file in `reference-content/syntax/*.json` (or create a new `*.json` file in `reference-content/syntax/`).
- **Comparisons:** Append an entry to `reference-content/comparisons/comparisons.json` (or a new `*.json` file).
- **Errors:** Append an entry to `reference-content/errors/errors.json` (or a new `*.json` file).
- **Snippets:** Append an entry to `reference-content/snippets/snippets.json` (or a new `*.json` file).
- Run `npm run validate:content` to verify all cross-references and required fields.

---

## Option B: In-App Content Studio

1. Open **Content Studio** from the left sidebar (`/studio`).
2. Choose **New Topic**, **New Syntax**, **New Comparison**, **New Error**, or **New Snippet** (or edit an existing item).
3. Fill in the form — live schema validation checks required fields, ID uniqueness, category existence, and related topic links.
4. Click **Save to Local Vault** to immediately index the new entry in MiniSearch and browse it in the app.
5. Click **Export Canonical File** to download the `.md` (with YAML frontmatter) or `.json` file and commit it directly into `reference-content/`.
