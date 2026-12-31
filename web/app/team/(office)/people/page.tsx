import { Suspense } from "react";
import Loading from "@/components/team/loading";
import { AddPerson, PersonForms } from "@/components/team/people-forms";
import { loadOffice, Me, TeamMember } from "@/lib/office";

export default function People() {
  return (
    <Suspense fallback={<Loading />}>
      <Team />
    </Suspense>
  );
}

async function Team() {
  const [team, me] = await Promise.all([
    loadOffice<TeamMember[]>("/admin/staff"),
    loadOffice<Me>("/staff/me"),
  ]);
  if (!team || !me) return null;

  return (
    <main className="grid gap-x-12 gap-y-10 p-5 sm:p-8 xl:grid-cols-[1fr_24rem]">
      <section className="min-w-0">
        <h1 className="text-4xl font-bold leading-none tracking-tight">People</h1>
        <p className="mt-2.5 max-w-prose">
          Front desk sees visits, leads, conversations and call-backs. Admins also see the overview and
          this page.
        </p>
        <ul className="mt-7 border-b border-ink/15">
          {team.map((person) => (
            <li key={person.id} className="border-t border-ink/15 py-5">
              <div className="flex flex-wrap items-baseline justify-between gap-x-4">
                <p className="min-w-0">
                  <strong className="text-lg font-semibold">{person.full_name}</strong>{" "}
                  {person.id === me.id && "(you)"}
                  <br />
                  <span className="[overflow-wrap:anywhere]">{person.email}</span>
                </p>
                <span className={`rounded-full px-3 text-sm font-semibold leading-6 ${person.active ? "bg-gum" : "border border-ink"}`}>
                  {!person.active ? "Switched off" : person.role === "admin" ? "Admin" : "Front desk"}
                </span>
              </div>
              {person.id !== me.id && <div className="mt-2"><PersonForms person={person} /></div>}
            </li>
          ))}
        </ul>
      </section>
      <div><AddPerson /></div>
    </main>
  );
}
