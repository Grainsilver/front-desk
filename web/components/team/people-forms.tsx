"use client";

import { ReactNode, useActionState } from "react";
import { addPerson, changeAccess, resetPassword } from "@/app/team/actions";
import { JobChoice } from "@/components/team/job-forms";
import SavedNote from "@/components/team/saved-note";
import type { Job, TeamMember } from "@/lib/office";

const field = "mt-1 block w-full rounded-xl bg-white px-3.5 py-2.5 text-base font-normal";
const quiet =
  "rounded-full border-2 border-ink px-4 py-1.5 font-semibold hover:bg-ink hover:text-white disabled:opacity-60";

function RoleChoice({ value, className }: { value: string; className: string }) {
  return (
    <select name="role" defaultValue={value} className={className}>
      <option value="staff">Staff</option>
      <option value="admin">Admin</option>
    </select>
  );
}

export function AddPerson({ jobs }: { jobs: Job[] }) {
  const [state, action, saving] = useActionState(addPerson, {});

  return (
    <form action={action} className="space-y-4 rounded-[1.75rem] bg-blush p-5 sm:p-7">
      <h2 className="text-xl font-semibold">Add someone</h2>
      <label className="block text-sm font-semibold">
        Full name
        <input name="full_name" required autoComplete="off" className={field} />
      </label>
      <label className="block text-sm font-semibold">
        Email
        <input name="email" type="email" required autoComplete="off" className={field} />
      </label>
      <label className="block text-sm font-semibold">
        Role
        <RoleChoice value="staff" className={field} />
      </label>
      <p className="text-sm">Admins also see the overview, documents, settings and everyone&apos;s requests.</p>
      <JobChoice jobs={jobs} />
      <label className="block text-sm font-semibold">
        First password, at least 10 characters
        <input
          name="password" type="password" required minLength={10} autoComplete="new-password" className={field}
        />
      </label>
      <button disabled={saving} className="rounded-full bg-berry px-5 py-2 font-semibold text-white disabled:opacity-60">
        {saving ? "Adding…" : "Add to the team"}
      </button>
      <SavedNote state={state} />
    </form>
  );
}

type PersonProps = { person: TeamMember; isMe: boolean; children: ReactNode };

// The jobs form comes in as children. Nobody can change their own access here.
export function PersonForms({ person, isMe, children }: PersonProps) {
  const [access, changeAction, changing] = useActionState(changeAccess, {});
  const [password, passwordAction, resetting] = useActionState(resetPassword, {});

  return (
    <details>
      <summary className="cursor-pointer underline underline-offset-4">{isMe ? "Change jobs" : "Change jobs or access"}</summary>
      <div className="mt-4 space-y-6">
        {children}
        {!isMe && (
          <>
            <form action={changeAction} className="flex flex-wrap items-end gap-3">
              <input type="hidden" name="id" value={person.id} />
              <label className="text-sm font-semibold">
                Role
                <RoleChoice key={person.role} value={person.role} className="mt-1 block rounded-xl bg-blush px-3 py-2 text-base font-normal" />
              </label>
              <label className="text-sm font-semibold">
                Login
                <select
                  key={String(person.active)}
                  name="active"
                  defaultValue={String(person.active)}
                  className="mt-1 block rounded-xl bg-blush px-3 py-2 text-base font-normal"
                >
                  <option value="true">Can log in</option>
                  <option value="false">Switched off</option>
                </select>
              </label>
              <button disabled={changing} className={quiet}>Save access</button>
              <SavedNote state={access} />
            </form>
            <form action={passwordAction} className="flex flex-wrap items-end gap-3">
              <input type="hidden" name="id" value={person.id} />
              <label className="text-sm font-semibold">
                New password
                <input
                  name="password" type="password" required minLength={10} autoComplete="new-password"
                  className="mt-1 block rounded-xl bg-blush px-3 py-2 text-base font-normal"
                />
              </label>
              <button disabled={resetting} className={quiet}>Set password</button>
              <SavedNote state={password} />
            </form>
          </>
        )}
      </div>
    </details>
  );
}
