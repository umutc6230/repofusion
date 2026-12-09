import React from "react";

// shortcut: PRD icin yeterli alt kume (baslik, liste, checkbox, tablo, kod, alinti, kalin, kod ici).
// Daha zengin Markdown gerekirse react-markdown eklenmeli. HTML hic yorumlanmaz (XSS yok).

function inline(text: string, keyBase: string): React.ReactNode[] {
  const out: React.ReactNode[] = [];
  const re = /(\*\*[^*]+\*\*|`[^`]+`)/g;
  let last = 0;
  let m: RegExpExecArray | null;
  let i = 0;
  while ((m = re.exec(text))) {
    if (m.index > last) out.push(text.slice(last, m.index));
    const tok = m[0];
    out.push(
      tok.startsWith("**") ? (
        <strong key={`${keyBase}-${i++}`} className="font-semibold text-slate-50">
          {tok.slice(2, -2)}
        </strong>
      ) : (
        <code key={`${keyBase}-${i++}`} className="rounded bg-slate-800 px-1 py-0.5 font-mono text-[11px] text-sky-300">
          {tok.slice(1, -1)}
        </code>
      )
    );
    last = m.index + tok.length;
  }
  if (last < text.length) out.push(text.slice(last));
  return out;
}

const cells = (row: string) =>
  row
    .trim()
    .replace(/^\||\|$/g, "")
    .split("|")
    .map((c) => c.trim());

export function Markdown({ source }: { source: string }) {
  const lines = source.replace(/\r\n/g, "\n").split("\n");
  const blocks: React.ReactNode[] = [];
  let i = 0;
  let k = 0;
  const key = () => `b${k++}`;

  while (i < lines.length) {
    const line = lines[i];
    const t = line.trim();

    if (!t) {
      i++;
      continue;
    }

    if (t.startsWith("```")) {
      const body: string[] = [];
      i++;
      while (i < lines.length && !lines[i].trim().startsWith("```")) body.push(lines[i++]);
      i++;
      blocks.push(
        <pre key={key()} className="overflow-x-auto rounded-lg border border-slate-800 bg-slate-950 p-3 font-mono text-[11px] text-slate-200">
          {body.join("\n")}
        </pre>
      );
      continue;
    }

    const h = /^(#{1,4})\s+(.*)$/.exec(t);
    if (h) {
      const level = h[1].length;
      const cls = [
        "text-lg font-extrabold text-slate-50 mt-2",
        "text-base font-bold text-slate-50 mt-4 border-b border-slate-800 pb-1",
        "text-sm font-bold text-sky-300 mt-3",
        "text-xs font-bold uppercase tracking-wide text-slate-300 mt-2",
      ][level - 1];
      const Tag = `h${level}` as "h1";
      blocks.push(
        <Tag key={key()} className={cls}>
          {inline(h[2], "h")}
        </Tag>
      );
      i++;
      continue;
    }

    if (/^(-{3,}|\*{3,})$/.test(t)) {
      blocks.push(<hr key={key()} className="border-slate-800" />);
      i++;
      continue;
    }

    if (t.startsWith("|")) {
      const rows: string[][] = [];
      while (i < lines.length && lines[i].trim().startsWith("|")) {
        const r = lines[i++].trim();
        if (!/^\|?[\s:|-]+\|?$/.test(r)) rows.push(cells(r));
      }
      const [head, ...rest] = rows;
      blocks.push(
        <div key={key()} className="overflow-x-auto rounded-lg border border-slate-800">
          <table className="w-full text-left text-xs">
            <thead className="bg-slate-950 text-slate-300">
              <tr>{head?.map((c, j) => <th key={j} className="px-3 py-2">{inline(c, `th${j}`)}</th>)}</tr>
            </thead>
            <tbody className="divide-y divide-slate-800">
              {rest.map((r, ri) => (
                <tr key={ri}>{r.map((c, j) => <td key={j} className="px-3 py-1.5 text-slate-300">{inline(c, `td${ri}-${j}`)}</td>)}</tr>
              ))}
            </tbody>
          </table>
        </div>
      );
      continue;
    }

    if (t.startsWith(">")) {
      const body: string[] = [];
      while (i < lines.length && lines[i].trim().startsWith(">")) body.push(lines[i++].trim().replace(/^>\s?/, ""));
      blocks.push(
        <blockquote key={key()} className="border-l-2 border-sky-500/60 pl-3 text-slate-400">
          {inline(body.join(" "), "q")}
        </blockquote>
      );
      continue;
    }

    const isItem = (s: string) => /^\s*([-*+]|\d+\.)\s+/.test(s);
    if (isItem(line)) {
      const ordered = /^\s*\d+\./.test(line);
      const items: React.ReactNode[] = [];
      while (i < lines.length && isItem(lines[i])) {
        const raw = lines[i];
        const indent = raw.length - raw.trimStart().length;
        let text = raw.trim().replace(/^([-*+]|\d+\.)\s+/, "");
        const cb = /^\[( |x|X)\]\s+/.exec(text);
        if (cb) text = text.slice(cb[0].length);
        items.push(
          <li key={i} className="flex items-start gap-2" style={{ marginLeft: Math.min(indent, 8) * 6 }}>
            {cb ? (
              <span
                aria-hidden
                className={`mt-0.5 inline-flex h-3.5 w-3.5 shrink-0 items-center justify-center rounded border text-[9px] ${
                  cb[1] === " " ? "border-slate-600" : "border-emerald-500 bg-emerald-500/20 text-emerald-300"
                }`}
              >
                {cb[1] === " " ? "" : "✓"}
              </span>
            ) : (
              <span aria-hidden className="mt-1.5 h-1 w-1 shrink-0 rounded-full bg-slate-500" />
            )}
            <span>{inline(text, `li${i}`)}</span>
          </li>
        );
        i++;
      }
      const ListTag = ordered ? "ol" : "ul";
      blocks.push(
        <ListTag key={key()} className="space-y-1">
          {items}
        </ListTag>
      );
      continue;
    }

    const para: string[] = [];
    while (i < lines.length && lines[i].trim() && !/^(#{1,4}\s|```|\||>|\s*([-*+]|\d+\.)\s)/.test(lines[i])) {
      para.push(lines[i++].trim());
    }
    if (para.length === 0) para.push(lines[i++].trim());
    blocks.push(
      <p key={key()} className="leading-relaxed">
        {inline(para.join(" "), "p")}
      </p>
    );
  }

  return <div className="space-y-2.5 text-xs text-slate-300">{blocks}</div>;
}
