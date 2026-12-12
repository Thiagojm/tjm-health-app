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
