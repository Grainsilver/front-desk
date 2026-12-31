"use client";

import { startTransition, SubmitEvent, useActionState, useState } from "react";
import { addService, changeService, saveFacts, saveHours } from "@/app/team/actions";
import SavedNote from "@/components/team/saved-note";
import type { ServiceSettings, Settings } from "@/lib/office";
import { sentence } from "@/lib/words";

const DAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

const field = "mt-1 block w-full rounded-xl bg-blush px-3 py-2 text-base font-normal";
const quiet =
  "rounded-full border-2 border-ink px-4 py-1.5 font-semibold hover:bg-ink hover:text-white disabled:opacity-60";

// Sends a form without clearing it, so nothing typed is lost if something is wrong.
const keepTyped = (action: (form: FormData) => void) => (event: SubmitEvent<HTMLFormElement>) => {
  event.preventDefault();
  const form = new FormData(event.currentTarget);
  startTransition(() => action(form));
};

function ServiceFields({ service }: { service?: ServiceSettings }) {
  return (
    <>
      <label className="min-w-36 flex-1 text-sm font-semibold">
        Service
        <input
          name="name" required maxLength={30} autoComplete="off"
          defaultValue={service && sentence(service.name)} className={field}
        />
      </label>
      <label className="w-28 text-sm font-semibold">
        Price in $
        <input
          name="price_usd" type="number" required min={0} max={100000} step={1}
          defaultValue={service?.price_usd} className={field}
        />
      </label>
      <label className="w-28 text-sm font-semibold">
        Minutes
        <input
          name="duration_minutes" type="number" required min={5} max={480} step={5}
          defaultValue={service?.duration_minutes} className={field}
        />
      </label>
    </>
  );
}

export function ServiceForm({ service }: { service: ServiceSettings }) {
  const [state, action, saving] = useActionState(changeService, {});

  return (
    <form onSubmit={keepTyped(action)} className="flex flex-wrap items-end gap-3 border-t border-ink/15 py-4">
      <input type="hidden" name="id" value={service.id} />
      <ServiceFields service={service} />
      <label className="text-sm font-semibold">
        Offered
        <select name="active" defaultValue={String(service.active)} className={field}>
          <option value="true">Yes</option>
          <option value="false">No, hide it</option>
        </select>
      </label>
      <button disabled={saving} className={quiet}>{saving ? "Saving…" : "Save"}</button>
      <SavedNote state={state} />
    </form>
  );
}

export function AddService() {
  const [state, action, saving] = useActionState(addService, {});

  return (
    <form action={action} className="flex flex-wrap items-end gap-3 border-y border-ink/15 py-4">
      <ServiceFields />
      <button disabled={saving} className="rounded-full bg-berry px-5 py-2 font-semibold text-white disabled:opacity-60">
        {saving ? "Adding…" : "Add service"}
      </button>
      <SavedNote state={state} />
    </form>
  );
}

function DayRow({ day, name, saved }: { day: number; name: string; saved?: Settings["hours"][number] }) {
  const [open, setOpen] = useState(saved !== undefined);
  const time = "rounded-xl bg-blush px-3 py-2";

  return (
    <li className="grid min-h-16 grid-cols-[1fr_auto] items-center gap-x-4 gap-y-1 border-t border-ink/15 py-2 sm:grid-cols-[9rem_6rem_1fr]">
      <span className="font-semibold">{name}</span>
      <label className="flex items-center gap-2">
        <input
          type="checkbox" name={`open-${day}`} checked={open}
          onChange={(event) => setOpen(event.target.checked)} className="size-5 accent-berry"
        />
        Open
      </label>
      {open ? (
        <span className="col-span-2 flex items-center gap-2 sm:col-span-1">
          <input
            type="time" step={1800} required name={`opens-${day}`} aria-label={`${name}, opens`}
            defaultValue={saved?.opens.slice(0, 5) ?? "09:00"} className={time}
          />
          to
          <input
            type="time" step={1800} required name={`closes-${day}`} aria-label={`${name}, closes`}
            defaultValue={saved?.closes.slice(0, 5) ?? "17:00"} className={time}
          />
        </span>
      ) : (
        <span className="col-span-2 sm:col-span-1">Closed all day</span>
      )}
    </li>
  );
}

export function HoursForm({ hours }: { hours: Settings["hours"] }) {
  const [state, action, saving] = useActionState(saveHours, {});

  return (
    <form onSubmit={keepTyped(action)}>
      <ul className="border-b border-ink/15">
        {DAYS.map((name, index) => (
          <DayRow
            key={name} day={index + 1} name={name}
            saved={hours.find(({ weekday }) => weekday === index + 1)}
          />
        ))}
      </ul>
      <div className="mt-4 flex flex-wrap items-center gap-4">
        <button disabled={saving} className={quiet}>{saving ? "Saving…" : "Save hours"}</button>
        <SavedNote state={state} />
      </div>
    </form>
  );
}

export function FactsForm({ facts }: { facts: string }) {
  const [state, action, saving] = useActionState(saveFacts, {});

  return (
    <form onSubmit={keepTyped(action)}>
      <textarea
        name="facts" rows={8} maxLength={3000} defaultValue={facts}
        aria-labelledby="facts-title"
        placeholder={"Parking is free behind the building.\nWe see children from age 3."}
        className="w-full rounded-2xl bg-white p-4 placeholder:text-ink/60"
      />
      <div className="mt-3 flex flex-wrap items-center gap-4">
        <button disabled={saving} className="rounded-full bg-berry px-5 py-2 font-semibold text-white disabled:opacity-60">
          {saving ? "Saving…" : "Save"}
        </button>
        <SavedNote state={state} />
      </div>
    </form>
  );
}
