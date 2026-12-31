"use client";

import Link from "next/link";
import { useActionState } from "react";
import { assignRequest, closeRequest } from "@/app/team/actions";
import SavedNote from "@/components/team/saved-note";
import type { Handoff, Requests } from "@/lib/office";
import { phone, when } from "@/lib/words";

type Props = {
  request: Handoff;
  timeZone: string;
  // Admins see who has each request. Everyone else only sees their own.
  showsWho: boolean;
  people?: Requests["people"];
};

export default function RequestCard({ request, timeZone, showsWho, people = [] }: Props) {
  const [state, action, closing] = useActionState(closeRequest, {});

  return (
    <li className="py-5 first:pt-0 last:pb-0">
      <p className="flex flex-wrap items-center gap-x-3 gap-y-1">
        <strong className="text-lg font-semibold">{request.customer_name}</strong>
        {request.job && (
          <span className="rounded-full bg-gum px-3 text-sm font-semibold leading-6">{request.job}</span>
        )}
        {showsWho && !request.assigned_name && (
          <span className="rounded-full bg-berry px-3 text-sm font-semibold leading-6 text-white">
            Needs someone
          </span>
        )}
      </p>
      <p className="mt-1 [overflow-wrap:anywhere]">{request.reason}</p>
      <p className="mt-1 text-sm">
        Asked {when(request.created_at, timeZone)}
        {showsWho && request.assigned_name && `, with ${request.assigned_name}`}
      </p>
      <div className="mt-3 flex flex-wrap items-center gap-x-4 gap-y-2">
        <form action={action}>
          <input type="hidden" name="id" value={request.id} />
          <button
            disabled={closing}
            className="rounded-full bg-berry px-4 py-1.5 font-semibold text-white disabled:opacity-60"
          >
            {closing ? "Saving…" : "Mark as done"}
          </button>
        </form>
        <a href={`tel:${request.phone}`} className="underline underline-offset-4">{phone(request.phone)}</a>
        <Link href={`/team/conversations/${request.conversation_id}`} className="underline underline-offset-4">
          Read the chat
        </Link>
        <SavedNote state={state} />
      </div>
      {people.length > 0 && <GiveTo request={request} people={people} />}
    </li>
  );
}

function GiveTo({ request, people }: { request: Handoff; people: Requests["people"] }) {
  const [state, action, saving] = useActionState(assignRequest, {});

  return (
    <form action={action} className="mt-3 flex flex-wrap items-center gap-3">
      <input type="hidden" name="id" value={request.id} />
      <label className="flex items-center gap-2 text-sm font-semibold">
        Give to
        <select
          key={request.assigned_to} name="staff_id" required defaultValue={request.assigned_to ?? ""}
          className="rounded-xl bg-white px-3 py-2 text-base font-normal"
        >
          <option value="" disabled>Choose someone</option>
          {people.map((person) => (
            <option key={person.id} value={person.id}>{person.full_name}</option>
          ))}
        </select>
      </label>
      <button
        disabled={saving}
        className="rounded-full border-2 border-ink px-4 py-1 font-semibold hover:bg-ink hover:text-white disabled:opacity-60"
      >
        {saving ? "Saving…" : "Save"}
      </button>
      <SavedNote state={state} />
    </form>
  );
}
