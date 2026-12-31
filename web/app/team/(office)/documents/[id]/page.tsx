import Link from "next/link";
import { notFound } from "next/navigation";
import { Suspense } from "react";
import { ApproveDocument, CheckAgain, DeleteDocument } from "@/components/team/document-forms";
import DocumentText from "@/components/team/document-text";
import Loading from "@/components/team/loading";
import { DocumentView, findOffice, Flag } from "@/lib/office";
import { documentState, when } from "@/lib/words";

type Params = Pick<PageProps<"/team/documents/[id]">, "params">;

const LEVELS = {
  high: { label: "Serious", style: "bg-berry text-white" },
  medium: { label: "Look at this", style: "bg-gum" },
  low: { label: "Minor", style: "border border-ink" },
};

export default function DocumentPage({ params }: Params) {
  return (
    <Suspense fallback={<Loading />}>
      <Review params={params} />
    </Suspense>
  );
}

async function Review({ params }: Params) {
  const { id } = await params;
  const view = /^\d{1,15}$/.test(id) ? await findOffice<DocumentView>(`/admin/documents/${id}`) : null;
  if (!view) notFound();

  const { document, pages, flags, timezone } = view;

  return (
    <main className="p-5 sm:p-8">
      <Link href="/team/documents" className="underline underline-offset-4">All documents</Link>
      <h1 className="mt-4 text-4xl font-bold leading-none tracking-tight [overflow-wrap:anywhere]">
        {document.title}
      </h1>

      <div className="mt-6 max-w-3xl rounded-[1.75rem] bg-blush p-5 sm:p-7">
        <h2 className="text-xl font-semibold">{documentState(document)}</h2>
        {document.status === "checking" && (
          <p className="mt-1.5">This takes a minute or two. You can leave this page.</p>
        )}
        {document.status === "approved" && (
          <p className="mt-1.5">
            {document.approved_by} approved it
            {document.approved_at && `, ${when(document.approved_at, timezone)}`}. Your receptionist
            answers questions from it.
          </p>
        )}
        {document.status === "ready" && (
          <p className="mt-1.5">
            {document.ai_checked
              ? "Your receptionist can't use this yet. Read it, then decide. The check can miss things."
              : "The AI check didn't finish, so there may be problems we haven't found. Check it again, or read it carefully yourself."}
          </p>
        )}
        <div className="mt-4 flex flex-wrap items-center gap-x-5 gap-y-3">
          {document.status === "ready" && (
            <>
              <ApproveDocument document={document} />
              <CheckAgain id={document.id} />
            </>
          )}
          {document.status !== "checking" && <DeleteDocument id={document.id} />}
        </div>
      </div>

      <div className="mt-10 grid gap-x-12 gap-y-10 xl:grid-cols-[26rem_1fr]">
        <section aria-labelledby="flags-title" className="min-w-0">
          <h2 id="flags-title" className="text-xl font-semibold">What we found</h2>
          {flags.length === 0 ? (
            <p className="mt-2">
              {document.status === "checking"
                ? "Still looking."
                : document.ai_checked
                  ? "Nothing."
                  : "Nothing yet, but the check isn't complete."}
            </p>
          ) : (
            <ul className="mt-3">
              {flags.map((flag, index) => (
                <FlagItem key={index} flag={flag} />
              ))}
            </ul>
          )}
        </section>
        <section aria-labelledby="text-title" className="min-w-0">
          <h2 id="text-title" className="text-xl font-semibold">What the document says</h2>
          <DocumentText pages={pages} flags={flags} />
        </section>
      </div>
    </main>
  );
}

function FlagItem({ flag }: { flag: Flag }) {
  const level = LEVELS[flag.severity];
  return (
    <li className="border-t border-ink/15 py-4">
      <p className="flex flex-wrap items-center gap-x-3 gap-y-1">
        <strong className="font-semibold">{flag.category}</strong>
        <span className={`rounded-full px-3 text-sm font-semibold leading-6 ${level.style}`}>{level.label}</span>
      </p>
      <p className="mt-1.5 [overflow-wrap:anywhere]">{flag.problem}</p>
      <blockquote className="mt-2 rounded-xl bg-blush px-3 py-2 [overflow-wrap:anywhere]">
        “{flag.quote}”
      </blockquote>
      <p className="mt-2">{flag.suggestion}</p>
      <p className="mt-1 text-sm">
        <a href={`#page-${flag.page}`} className="underline underline-offset-4">Page {flag.page}</a>
        {flag.found_by_ai && ", noticed by the AI"}
      </p>
    </li>
  );
}
