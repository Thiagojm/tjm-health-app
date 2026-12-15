// Markdown → sanitized HTML for the in-app viewer (spec §4.7 "Rendering").
import { marked } from "marked";
import DOMPurify from "dompurify";

/** Renders Markdown with no remote resources: images, styles and embeds are removed. */
export function render(md: string): string {
  const html = marked.parse(md, { async: false, gfm: true }) as string;
  return DOMPurify.sanitize(html, {
    FORBID_TAGS: ["img", "style", "iframe", "object", "embed", "form", "input", "video", "audio", "source", "picture", "svg", "math"],
    FORBID_ATTR: ["style", "srcset"],
  });
}

/** Resolves `href` against the folder of `docPath`; `null` if it leaves the root. */
export function resolveRelative(docPath: string, href: string): string | null {
  const clean = decodeURIComponent(href.split("#")[0].split("?")[0]);
  if (!clean) return null;
  const parts = clean.startsWith("/") ? [] : docPath.split("/").slice(0, -1);
  for (const seg of clean.split("/")) {
    if (seg === "" || seg === ".") continue;
    if (seg === "..") {
      if (!parts.length) return null;
      parts.pop();
    } else parts.push(seg);
  }
  return parts.join("/");
}

export type LinkTarget =
  | { kind: "external"; url: string }
  | { kind: "document"; path: string }
  | { kind: "file"; path: string }
  | { kind: "anchor" }
  | { kind: "invalid" };

export function classifyLink(docPath: string, href: string): LinkTarget {
  if (href.startsWith("#")) return { kind: "anchor" };
  if (/^(https?:|mailto:)/i.test(href)) return { kind: "external", url: href };
  if (/^[a-z][a-z0-9+.-]*:/i.test(href)) return { kind: "invalid" };
  const path = resolveRelative(docPath, href);
  if (!path) return { kind: "invalid" };
  return path.toLowerCase().endsWith(".md") ? { kind: "document", path } : { kind: "file", path };
}

export type TextPart = { text: string; url?: string };

/**
 * Splits plain text (an action's notes) into text and links: `http(s)://` URLs, and
 * DOIs (`doi:10.…` or a bare `10.xxxx/…`) as `https://doi.org/…`. Trailing punctuation
 * stays in the text.
 */
export function linkParts(text: string): TextPart[] {
  const re = /https?:\/\/[^\s<>"]+|(?:doi:\s?)?\b10\.\d{4,9}\/[^\s<>"]+/gi;
  const parts: TextPart[] = [];
  let last = 0;
  for (const m of text.matchAll(re)) {
    const raw = m[0].replace(/[.,;:!?)\]]+$/, "");
    const start = m.index!;
    if (start > last) parts.push({ text: text.slice(last, start) });
    const url = /^https?:/i.test(raw) ? raw : "https://doi.org/" + raw.replace(/^doi:\s?/i, "");
    parts.push({ text: raw, url });
    last = start + raw.length;
  }
  if (last < text.length) parts.push({ text: text.slice(last) });
  return parts;
}
