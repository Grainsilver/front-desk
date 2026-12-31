"use client";

import { useActionState } from "react";
import { bookVisit } from "@/app/team/actions";
import SavedNote from "@/components/team/saved-note";

type Props = {
  service: string;
  date: string;
  slots: { value: string; label: string }[];
  customer?: { full_name: string; phone: string };
};

const field = "mt-1.5 block w-full rounded-xl bg-blush px-4 py-2.5 font-normal";

export default function BookingForm({ service, date, slots, customer }: Props) {
  const [state, action, saving] = useActionState(bookVisit, {});

  return (
    <form action={action} className="mt-9">
      <input type="hidden" name="service" value={service} />
      <input type="hidden" name="date" value={date} />

      <fieldset>
        <legend className="mb-3 text-xl font-semibold">Pick a time</legend>
        <div className="flex flex-wrap gap-2">
          {slots.map((slot) => (
            <label
              key={slot.value}
              className="cursor-pointer rounded-full border-2 border-ink px-4 py-1.5 font-semibold has-checked:bg-ink has-checked:text-white has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-berry"
            >
              <input type="radio" name="starts_at" value={slot.value} required className="sr-only" />
              {slot.label}
            </label>
          ))}
        </div>
      </fieldset>

      <div className="mt-8 grid gap-5 sm:grid-cols-2">
        <label className="font-semibold">
          Customer&apos;s full name
          <input name="customer_name" required autoComplete="off" defaultValue={customer?.full_name} className={field} />
        </label>
        <label className="font-semibold">
          Phone number
          <input name="phone" type="tel" required autoComplete="off" defaultValue={customer?.phone} className={field} />
        </label>
      </div>

      <div className="mt-7 flex flex-wrap items-center gap-4">
        <button disabled={saving} className="rounded-full bg-berry px-6 py-2.5 font-semibold text-white disabled:opacity-60">
          {saving ? "Booking…" : "Book the visit"}
        </button>
        <SavedNote state={state} />
      </div>
    </form>
  );
}
