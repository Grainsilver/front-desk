import Link from "next/link";
import { Suspense } from "react";
import { UploadDocument } from "@/components/team/document-forms";
import Loading from "@/components/team/loading";
import { Document, loadOffice } from "@/lib/office";
import { documentState, when } from "@/lib/words";

export default function Documents() {
  return (
    <Suspense fallback={<Loading />}>
      <Library />
    </Suspense>
  );
}

async function Library() {
  const { documents, timezone } = await loadOffice<{ documents: Document[]; timezone: string }>(
    "/admin/documents",
  );

  return (
    <main className="grid gap-x-12 gap-y-10 p-5 sm:p-8 xl:grid-cols-[1fr_24rem]">
      <section className="min-w-0">
        <h1 className="text-4xl font-bold leading-none tracking-tight">Documents</h1>
        <p className="mt-2.5 max-w-prose">
          Policies, aftercare sheets and other things customers ask about. We check each one for
          problems, and your receptionist only uses it after you approve it.
        </p>
        {documents.length === 0 ? (
          <p className="mt-7 border-t border-ink/15 py-5">
            No documents yet. Upload a PDF to teach your receptionist something new.
          </p>
        ) : (
          <ul className="mt-7 border-b border-ink/15">
            {documents.map((document) => (
              <li key={document.id} className="border-t border-ink/15">
                <Link
                  href={`/team/documents/${document.id}`}
                  className="flex flex-wrap items-center justify-between gap-x-6 gap-y-1 py-4 hover:bg-blush"
                >
                  <span className="min-w-0">
                    <strong className="text-lg font-semibold [overflow-wrap:anywhere]">{document.title}</strong>
                    <br />
                    <span className="text-sm">
                      {document.page_count === 1 ? "1 page" : `${document.page_count} pages`}, uploaded{" "}
                      {when(document.created_at, timezone)}
                    </span>
                  </span>
                  <span
                    className={`rounded-full px-3 text-sm font-semibold leading-6 ${
                      document.status === "approved" ? "bg-gum" : "border border-ink"
                    }`}
                  >
                    {documentState(document)}
                  </span>
                </Link>
              </li>
            ))}
          </ul>
        )}
      </section>
      <div><UploadDocument /></div>
    </main>
  );
}
