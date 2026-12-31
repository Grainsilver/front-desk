"use client";

import { startTransition, SubmitEvent, useActionState, useEffect, useRef, useState } from "react";
import {
  approveDocument,
  checkDocument,
  deleteDocument,
  Saved,
  uploadDocument,
} from "@/app/team/actions";
import SavedNote from "@/components/team/saved-note";
import type { Document } from "@/lib/office";

const LARGEST_FILE = 10 * 1024 * 1024;
const field = "mt-1 block w-full rounded-xl bg-white px-3 py-2 text-base font-normal";
const main = "rounded-full bg-berry px-5 py-2 font-semibold text-white disabled:opacity-60";
const quiet = "underline underline-offset-4 disabled:opacity-60";

export function UploadDocument() {
  const form = useRef<HTMLFormElement>(null);
  const [tooLarge, setTooLarge] = useState(false);
  const [state, action, uploading] = useActionState(uploadDocument, {});

  // Clears the form after it worked. If something is wrong, everything stays.
  useEffect(() => {
    if (state.done) form.current?.reset();
  }, [state]);

  function upload(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    const details = new FormData(event.currentTarget);
    const file = details.get("file");
    const large = file instanceof File && file.size > LARGEST_FILE;
    setTooLarge(large);
    if (!large) startTransition(() => action(details));
  }

  return (
    <form ref={form} onSubmit={upload} className="grid gap-4 rounded-[1.75rem] bg-blush p-5 sm:p-7">
      <h2 className="text-xl font-semibold">Upload a PDF</h2>
      <label className="text-sm font-semibold">
        Name
        <input
          name="title" required maxLength={120} autoComplete="off"
          placeholder="Aftercare for fillings" className={field}
        />
      </label>
      <label className="text-sm font-semibold">
        File
        <input name="file" type="file" required accept="application/pdf,.pdf" className={field} />
      </label>
      <p className="text-sm">
        Up to 10 MB and 60 pages. Google&apos;s AI reads it, so leave out anything about a patient.
      </p>
      <button disabled={uploading} className={`${main} justify-self-start`}>
        {uploading ? "Reading it…" : "Upload"}
      </button>
      <SavedNote state={tooLarge ? { problem: "Use a PDF under 10 MB." } : state} />
    </form>
  );
}

export function ApproveDocument({ document }: { document: Document }) {
  const warnings = [
    !document.ai_checked && "The AI check didn't finish.",
    document.serious_flags === 1 && "There is 1 serious problem.",
    document.serious_flags > 1 && `There are ${document.serious_flags} serious problems.`,
  ].filter(Boolean);

  return (
    <AskFirst
      action={approveDocument} id={document.id} open="Approve" style={main}
      question={`${warnings.join(" ")} Your receptionist will answer customers from this document.`.trim()}
      yes="Yes, use it" busy="Learning it…" no="Not yet"
    />
  );
}

export function DeleteDocument({ id }: { id: number }) {
  return (
    <AskFirst
      action={deleteDocument} id={id} open="Delete" style={quiet}
      question="Your receptionist will forget this document."
      yes="Yes, delete it" busy="Deleting…" no="Keep it"
    />
  );
}

export function CheckAgain({ id }: { id: number }) {
  const [state, action, starting] = useActionState(checkDocument, {});
  return (
    <form action={action} className="flex flex-wrap items-center gap-3">
      <input type="hidden" name="id" value={id} />
      <button disabled={starting} className={quiet}>{starting ? "Starting…" : "Check again"}</button>
      <SavedNote state={state} />
    </form>
  );
}

type Question = {
  action: (state: Saved, form: FormData) => Promise<Saved>;
  id: number;
  open: string;
  style: string;
  question: string;
  yes: string;
  busy: string;
  no: string;
};

function AskFirst({ action, id, open, style, question, yes, busy, no }: Question) {
  const [asking, setAsking] = useState(false);
  const [state, send, sending] = useActionState(action, {});

  if (!asking) return <button onClick={() => setAsking(true)} className={style}>{open}</button>;

  return (
    <form action={send} className="flex w-full flex-wrap items-center gap-x-4 gap-y-2">
      <input type="hidden" name="id" value={id} />
      <p className="w-full font-medium">{question}</p>
      <button disabled={sending} className={main}>{sending ? busy : yes}</button>
      <button type="button" disabled={sending} onClick={() => setAsking(false)} className={quiet}>{no}</button>
      <SavedNote state={state} />
    </form>
  );
}
