import type { Flag } from "@/lib/office";

// Shows the words we read from the PDF, with the problem parts marked.
export default function DocumentText({ pages, flags }: { pages: string[]; flags: Flag[] }) {
  return (
    <ol>
      {pages.map((text, index) => {
        const quotes = flags.filter((flag) => flag.page === index + 1).map((flag) => flag.quote);
        return (
          <li key={index} id={`page-${index + 1}`} className="mt-3 scroll-mt-6 border-t border-ink/15 pt-3">
            <p className="text-sm font-semibold">Page {index + 1}</p>
            <p className="mt-1.5 max-w-prose whitespace-pre-line [overflow-wrap:anywhere]">
              {text ? <Marked text={text} quotes={quotes} /> : "There is no text on this page."}
            </p>
          </li>
        );
      })}
    </ol>
  );
}

function Marked({ text, quotes }: { text: string; quotes: string[] }) {
  // Longest first, so a short quote can't cut a longer one in half.
  const patterns = [...quotes]
    .sort((a, b) => b.length - a.length)
    .map((quote) => quote.split(/\s+/).map(escape).join("\\s+"));
  if (patterns.length === 0) return text;

  // Splitting on a group keeps the matches, so every second part is a match.
  return text
    .split(new RegExp(`(${patterns.join("|")})`, "gi"))
    .map((part, index) =>
      index % 2 === 1 ? <mark key={index} className="rounded bg-gum px-0.5 text-ink">{part}</mark> : part,
    );
}

const escape = (word: string) => word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
