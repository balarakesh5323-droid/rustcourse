import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '../..');
const outFile = path.join(repoRoot, 'reference-content', 'projects', 'generated-index.json');

function countLines(filePath) {
  const raw = fs.readFileSync(filePath, 'utf8');
  if (raw.length === 0) return 0;
  return raw.split(/\r?\n/).length;
}

function collectFiles(dirPath, projectRoot) {
  const entries = fs.readdirSync(dirPath, { withFileTypes: true });
  const result = [];
  for (const entry of entries.sort((a, b) => a.name.localeCompare(b.name))) {
    if (entry.name === 'target' || entry.name === '.git') continue;
    const abs = path.join(dirPath, entry.name);
    const rel = path.relative(projectRoot, abs).replaceAll('\\', '/');
    if (entry.isDirectory()) {
      result.push(...collectFiles(abs, projectRoot));
    } else if (entry.isFile()) {
      const ext = path.extname(entry.name).toLowerCase();
      const kind =
        entry.name === 'Cargo.toml'
          ? 'manifest'
          : entry.name === 'README.md'
            ? 'readme'
            : ext === '.rs'
              ? 'rust'
              : ext === '.sql'
                ? 'migration'
                : 'other';
      result.push({
        relativePath: rel,
        repoPath: path.relative(repoRoot, abs).replaceAll('\\', '/'),
        kind,
        lines: countLines(abs),
        bytes: fs.statSync(abs).size,
      });
    }
  }
  return result;
}

function extractReadmeSummary(readmePath) {
  if (!fs.existsSync(readmePath)) return '';
  const text = fs.readFileSync(readmePath, 'utf8');
  const lines = text.split(/\r?\n/);
  const paragraphs = [];
  for (const line of lines) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith('#') || trimmed.startsWith('|') || trimmed.startsWith('```')) {
      if (paragraphs.length > 0) break;
      continue;
    }
    paragraphs.push(trimmed);
  }
  return paragraphs.join(' ').slice(0, 320);
}

function parseLessonNumber(dirName) {
  const m = /^(\d+)_/.exec(dirName);
  return m ? Number.parseInt(m[1], 10) : 999;
}

function humanizeTitle(dirName) {
  return dirName
    .replace(/^\d+_/, '')
    .split('_')
    .map((w) => {
      const upper = {
        axum: 'Axum',
        jwt: 'JWT',
        s3: 'S3',
        rbac: 'RBAC',
        openapi: 'OpenAPI',
        sqlx: 'SQLx',
        postgres: 'PostgreSQL',
        redis: 'Redis',
        serde: 'Serde',
      };
      return upper[w] ?? (w.charAt(0).toUpperCase() + w.slice(1));
    })
    .join(' ');
}

function main() {
  const rawMeta = execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1'], {
    cwd: repoRoot,
    encoding: 'utf8',
    maxBuffer: 10 * 1024 * 1024,
  });
  const metadata = JSON.parse(rawMeta);
  const workspaceIds = new Set(metadata.workspace_members);
  const workspacePackages = metadata.packages.filter((p) => workspaceIds.has(p.id));

  const projects = workspacePackages
    .map((pkg) => {
      const manifestDir = path.dirname(pkg.manifest_path);
      const relDir = path.relative(repoRoot, manifestDir).replaceAll('\\', '/');
      const dirName = path.basename(manifestDir);
      const lessonNumber = parseLessonNumber(dirName);
      const files = collectFiles(manifestDir, manifestDir);
      const readmePath = path.join(manifestDir, 'README.md');
      const dependencies = pkg.dependencies.map((d) => ({
        name: d.name,
        req: d.req,
        features: d.features ?? [],
        kind: d.kind ?? 'normal',
      }));
      const targets = pkg.targets.map((t) => ({
        name: t.name,
        kind: t.kind,
        srcPath: path.relative(repoRoot, t.src_path).replaceAll('\\', '/'),
      }));

      return {
        id: dirName,
        lessonNumber,
        title: humanizeTitle(dirName),
        packageName: pkg.name,
        version: pkg.version,
        edition: pkg.edition,
        directory: relDir,
        absoluteDirectory: manifestDir.replaceAll('\\', '/'),
        readmeSummary: extractReadmeSummary(readmePath),
        dependencies,
        targets,
        files,
        totalLines: files.reduce((acc, f) => acc + f.lines, 0),
      };
    })
    .sort((a, b) => a.lessonNumber - b.lessonNumber);

  fs.mkdirSync(path.dirname(outFile), { recursive: true });
  fs.writeFileSync(
    outFile,
    JSON.stringify(
      {
        generatedAt: new Date().toISOString(),
        workspaceRoot: repoRoot.replaceAll('\\', '/'),
        totalProjects: projects.length,
        projects,
      },
      null,
      2,
    ),
    'utf8',
  );
  console.log(`Indexed ${projects.length} Cargo workspace projects -> ${outFile}`);
}

main();
