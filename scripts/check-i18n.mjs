// t("...") anahtarlarinin src/locales/en.json'da karsiligi var mi, sarilmamis Turkce metin kaldi mi?
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

const en = JSON.parse(readFileSync("src/locales/en.json", "utf8"));
const files = [];
const walk = (d) =>
  readdirSync(d, { withFileTypes: true }).forEach((e) =>
    e.isDirectory() ? walk(join(d, e.name)) : /\.tsx?$/.test(e.name) && files.push(join(d, e.name))
  );
walk("src");

const used = new Set();
const problems = [];
const TR = /[çğıöşüÇĞİÖŞÜ]/;
for (const f of files) {
  const src = readFileSync(f, "utf8");
  for (const m of src.matchAll(/\bt\(\s*"((?:[^"\\]|\\.)*)"/g)) {
    const key = JSON.parse(`"${m[1]}"`);
    used.add(key);
    if (!(key in en)) problems.push(`${f}: en.json'da yok: ${key}`);
  }
  // t(...) anahtarlarini satir sayisini koruyarak sil; kalan Turkce metin sarilmamis demektir.
  const rest = src.replace(/\bt\(\s*"(?:[^"\\]|\\.)*"/g, (m) => "\n".repeat(m.split("\n").length - 1));
  rest.split("\n").forEach((line, i) => {
    const code = line.replace(/\/\/.*$|\/\*.*?\*\/|\{\/\*.*?\*\/\}/g, "");
    if (TR.test(code) && !/toLocale\w*Case\(|startsWith|\.test\(|\/\^/.test(code)) problems.push(`${f}:${i + 1}: sarilmamis metin: ${line.trim()}`);
  });
}
for (const k of Object.keys(en)) if (!used.has(k)) problems.push(`en.json: kullanilmayan anahtar: ${k}`);

if (problems.length) {
  console.error(problems.join("\n"));
  process.exit(1);
}
console.log(`i18n OK: ${used.size} anahtar`);
