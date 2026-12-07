import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

const { version, sha256 } = JSON.parse(
  await readFile(new URL("../src/app/ejecuciones/visualmanual.json", import.meta.url), "utf8"),
);
assert.match(version, /^v\d+\.\d+\.\d+$/);

const temp = process.argv[2] ? null : await mkdtemp(join(tmpdir(), "zedazo-visualmanual-"));
try {
  const archive = temp ? await downloadArchive(temp) : process.argv[2];
  await install(archive);
} finally {
  if (temp) await rm(temp, { recursive: true, force: true });
}

async function downloadArchive(directory) {
  const archive = join(directory, "visualmanual.zip");
  const url = `https://github.com/Alexendros/visualmanual/releases/download/${version}/visualmanual-${version}.zip`;
  const response = await fetch(url, { signal: AbortSignal.timeout(30000) });
  assert.equal(response.status, 200, "No se pudo descargar VisualManual");
  await writeFile(archive, Buffer.from(await response.arrayBuffer()));
  return archive;
}

async function install(archive) {
  assert.equal(
    createHash("sha256").update(await readFile(archive)).digest("hex"),
    sha256,
    "El ZIP difiere de la publicación fijada",
  );

  const destination = new URL(`../public/visualmanual/${version}/`, import.meta.url);
  const files = [
    "LICENSE",
    "components.css",
    "tokens.css",
    "fonts/Geist-Variable.woff2",
    "fonts/GeistMono-Variable.woff2",
    "fonts/OFL.txt",
  ];

  const contents = files.map(name => {
    const raw = execFileSync("unzip", ["-p", archive, `${version}/${name}`]);
    const content = name === "tokens.css"
      ? raw.toString("utf8").replace(
          /:root:not\(\[data-theme\]\)|:root|\[data-theme="(?:light|dark)"\]/g,
          selector => selector === ":root"
            ? ".vm-adoption"
            : `html${selector.replace(":root", "")} .vm-adoption`,
        )
      : raw;
    return [name, content];
  });

  for (const [name, content] of contents) {
    const file = new URL(name, destination);
    await mkdir(new URL("./", file), { recursive: true });
    await writeFile(file, content);
  }
}
