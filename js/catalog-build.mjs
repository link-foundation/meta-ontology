import { execFileSync } from 'node:child_process';
import { writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const repository = fileURLToPath(new URL('../', import.meta.url));
const binary =
  process.env.META_ONTOLOGY_BIN ??
  fileURLToPath(
    new URL(
      `../target/debug/meta-ontology${process.platform === 'win32' ? '.exe' : ''}`,
      import.meta.url,
    ),
  );
const catalog = execFileSync(binary, ['--data', 'data', 'export-json'], {
  cwd: repository,
  maxBuffer: 8 * 1024 * 1024,
});
await writeFile(new URL('./catalog.json', import.meta.url), catalog);
