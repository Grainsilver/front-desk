"use client";

import { useActionState, useState } from "react";
import { cancelVisit } from "@/app/team/actions";
import SavedNote from "@/components/team/saved-note";

// Asks once more, because a cancelled time can be taken by someone else.
export default function CancelVisit({ id, phone }: { id: number; phone: string }) {
  const [asking, setAsking] = useState(false);
  const [state, action, saving] = useActionState(cancelVisit, {});

  if (!asking) {
    return (
      <button onClick={() => setAsking(true)} className="underline underline-offset-4">
        Cancel visit
      </button>
    );
  }

  return (
    <form action={action} className="flex flex-wrap items-center gap-3">
      <input type="hidden" name="id" value={id} />
      <input type="hidden" name="phone" value={phone} />
      <button disabled={saving} className="rounded-full bg-berry px-4 py-1.5 font-semibold text-white disabled:opacity-60">
        {saving ? "Cancelling…" : "Yes, cancel it"}
      </button>
      <button type="button" onClick={() => setAsking(false)} className="underline underline-offset-4">
        Keep it
      </button>
      <SavedNote state={state} />
    </form>
  );
}
