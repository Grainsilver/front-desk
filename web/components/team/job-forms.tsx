"use client";

import { startTransition, SubmitEvent, useActionState, useState } from "react";
import { addJob, changeJob, changeWork, deleteJob } from "@/app/team/actions";
import SavedNote from "@/components/team/saved-note";
import type { Job, TeamMember } from "@/lib/office";

const field = "mt-1 block w-full rounded-xl bg-blush px-3 py-2 text-base font-normal";
const quiet =
  "rounded-full border-2 border-ink px-4 py-1.5 font-semibold hover:bg-ink hover:text-white disabled:opacity-60";

export function JobChoice({ jobs, chosen = [] }: { jobs: Job[]; chosen?: number[] }) {
  if (jobs.length === 0) return <p>Add a job first, then choose who does it.</p>;
  return (
    <fieldset>
      <legend className="text-sm font-semibold">Jobs</legend>
      <div className="mt-1.5 flex flex-wrap gap-x-5 gap-y-1.5">
        {jobs.map((job) => (
          <label key={job.id} className="flex items-center gap-2">
            <input
              type="checkbox" name="job_ids" value={job.id}
              defaultChecked={chosen.includes(job.id)} className="size-5 accent-berry"
            />
            {job.name}
          </label>
        ))}
      </div>
    </fieldset>
  );
}

export function WorkForm({ person, jobs }: { person: TeamMember; jobs: Job[] }) {
  const [state, action, saving] = useActionState(changeWork, {});

  function save(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    startTransition(() => action(form));
  }

  return (
    <form
      // Starts again from what is saved, if someone else changed it.
      key={`${person.job_ids}-${person.away}-${jobs.length}`}
      onSubmit={save} className="space-y-3"
    >
      <input type="hidden" name="id" value={person.id} />
      <JobChoice jobs={jobs} chosen={person.job_ids} />
      <div className="flex flex-wrap items-end gap-3">
        <label className="text-sm font-semibold">
          Right now
          <select name="away" defaultValue={String(person.away)} className={field}>
            <option value="false">Here</option>
            <option value="true">Away, give their requests to others</option>
          </select>
        </label>
        <button disabled={saving} className={quiet}>{saving ? "Saving…" : "Save jobs"}</button>
        <SavedNote state={state} />
      </div>
    </form>
  );
}

function JobFields({ job }: { job?: Job }) {
  return (
    <>
      <label className="w-full text-sm font-semibold sm:w-52">
        Job
        <input
          name="name" required maxLength={40} autoComplete="off" defaultValue={job?.name}
          placeholder={job ? undefined : "Emergencies"} className={field}
        />
      </label>
      <label className="min-w-60 flex-1 text-sm font-semibold">
        What it covers
        <input
          name="description" required maxLength={200} autoComplete="off" defaultValue={job?.description}
          placeholder={job ? undefined : "Pain, swelling or a broken tooth"} className={field}
        />
      </label>
    </>
  );
}

export function JobForm({ job }: { job: Job }) {
  const [saved, save, saving] = useActionState(changeJob, {});
  const [deleted, remove, deleting] = useActionState(deleteJob, {});
  const [asking, setAsking] = useState(false);

  function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    startTransition(() => save(form));
  }

  return (
    <li className="border-t border-ink/15 py-4">
      <form onSubmit={submit} className="flex flex-wrap items-end gap-3">
        <input type="hidden" name="id" value={job.id} />
        <JobFields job={job} />
        <button disabled={saving} className={quiet}>{saving ? "Saving…" : "Save"}</button>
        {!asking && (
          <button type="button" onClick={() => setAsking(true)} className="py-1.5 underline underline-offset-4">
            Delete
          </button>
        )}
        <SavedNote state={saved} />
      </form>
      {asking && (
        <form action={remove} className="mt-3 flex flex-wrap items-center gap-4">
          <input type="hidden" name="id" value={job.id} />
          <p className="font-medium">Delete {job.name}? Open requests stay with whoever has them.</p>
          <button disabled={deleting} className="rounded-full bg-berry px-4 py-1.5 font-semibold text-white disabled:opacity-60">
            {deleting ? "Deleting…" : "Yes, delete it"}
          </button>
          <button type="button" onClick={() => setAsking(false)} className="underline underline-offset-4">Keep it</button>
          <SavedNote state={deleted} />
        </form>
      )}
    </li>
  );
}

export function AddJob() {
  const [state, action, saving] = useActionState(addJob, {});

  return (
    <form action={action} className="flex flex-wrap items-end gap-3 border-y border-ink/15 py-4">
      <JobFields />
      <button disabled={saving} className="rounded-full bg-berry px-5 py-2 font-semibold text-white disabled:opacity-60">
        {saving ? "Adding…" : "Add job"}
      </button>
      <SavedNote state={state} />
    </form>
  );
}
