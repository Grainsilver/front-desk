"use client";

import Link from "next/link";
import { useActionState } from "react";
import { saveLead } from "@/app/team/actions";
import SavedNote from "@/components/team/saved-note";
import type { Lead } from "@/lib/office";
import { phone, sentence } from "@/lib/words";

export const STATUS_WORDS = { new: "New", contacted: "Contacted", booked: "Booked", lost: "Lost" };

export default function LeadCard({ lead, asked }: { lead: Lead; asked: string }) {
  const [state, action, saving] = useActionState(saveLead, {});

  return (
    <li className="grid gap-x-8 gap-y-3 border-t border-ink/15 py-5 md:grid-cols-[1fr_1.4fr]">
      <div className="min-w-0">
        <p className="text-lg font-semibold leading-tight">{lead.full_name}</p>
        <p className="mt-0.5 [overflow-wrap:anywhere]">{sentence(lead.interest)}</p>
        <p className="mt-1.5 flex flex-wrap gap-x-4 text-sm">
          <span>{asked}</span>
          <a href={`tel:${lead.phone}`} className="underline underline-offset-4">{phone(lead.phone)}</a>
          <Link href={`/team/conversations/${lead.conversation_id}`} className="underline underline-offset-4">
            Read the chat
          </Link>
        </p>
      </div>

      <form action={action} className="flex flex-wrap items-end gap-3">
        <input type="hidden" name="id" value={lead.id} />
        <label className="text-sm font-semibold">
          Status
          <select
            key={lead.status}
            name="status"
            defaultValue={lead.status}
            className="mt-1 block rounded-xl bg-blush px-3 py-2 text-base font-normal"
          >
            {Object.entries(STATUS_WORDS).map(([value, word]) => (
              <option key={value} value={value}>{word}</option>
            ))}
          </select>
        </label>
        <label className="min-w-40 flex-1 text-sm font-semibold">
          Note
          <input
            key={lead.notes}
            name="notes"
            defaultValue={lead.notes}
            maxLength={1000}
            className="mt-1 block w-full rounded-xl bg-blush px-3 py-2 text-base font-normal"
          />
        </label>
        <button
          disabled={saving}
          className="rounded-full border-2 border-ink px-4 py-1.5 font-semibold hover:bg-ink hover:text-white disabled:opacity-60"
        >
          {saving ? "Saving…" : "Save"}
        </button>
        <SavedNote state={state} />
      </form>
    </li>
  );
}
