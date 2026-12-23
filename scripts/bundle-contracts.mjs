import { readdir, readFile, writeFile, mkdir } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    '..',
    'contracts',
);
const OUT = path.join(ROOT, 'dist');

async function* walk(dir) {
    for (const entry of await readdir(dir, { withFileTypes: true })) {
        const full = path.join(dir, entry.name);
        if (entry.isDirectory()) {
            if (full !== OUT) yield* walk(full);
        } else if (entry.name.endsWith('.schema.json')) {
            yield full;
        }
    }
}

async function readSchema(file) {
    return JSON.parse(await readFile(file, 'utf8'));
}

// Рекурсивно заменяет внешние $ref на ссылки в #/$defs/<title>,
// а сами схемы складывает в defs.
async function inline(node, file, defs, sources) {
    if (Array.isArray(node)) {
        const out = [];
        for (const item of node) out.push(await inline(item, file, defs, sources));
        return out;
    }
    if (node === null || typeof node !== 'object') return node;

    if (typeof node.$ref === 'string' && !node.$ref.startsWith('#')) {
        const target = path.resolve(path.dirname(file), node.$ref);
        const schema = await readSchema(target);
        const name =
            schema.title ?? path.basename(target).replace('.schema.json', '');

        if (sources.has(name)) {
            if (sources.get(name) !== target) {
                throw new Error(
                    `Конфликт имён "${name}": ${sources.get(name)} и ${target}`,
                );
            }
        } else {
            sources.set(name, target);
            defs[name] = null; // резервируем имя (защита от циклов)
            const { $schema, $id, ...rest } = schema;
            defs[name] = await inline(rest, target, defs, sources);
        }

        const { $ref, ...siblings } = node;
        return { ...siblings, $ref: `#/$defs/${name}` };
    }

    const out = {};
    for (const [key, value] of Object.entries(node)) {
        out[key] = await inline(value, file, defs, sources);
    }
    return out;
}

async function main() {
    let count = 0;
    for await (const file of walk(ROOT)) {
        const schema = await readSchema(file);
        const defs = {};
        const result = await inline(schema, file, defs, new Map());

        if (Object.keys(defs).length > 0) {
            result.$defs = { ...(result.$defs ?? {}), ...defs };
        }

        const outFile = path.join(OUT, path.relative(ROOT, file));
        await mkdir(path.dirname(outFile), { recursive: true });
        await writeFile(outFile, JSON.stringify(result, null, 2) + '\n');
        console.log('bundled:', path.relative(ROOT, file));
        count++;
    }
    console.log(`Готово: ${count} файл(ов) в contracts/dist`);
}

main().catch((e) => {
    console.error(e);
    process.exit(1);
});