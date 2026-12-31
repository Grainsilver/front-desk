import { Suspense } from "react";
import { AddJob, JobForm, WorkForm } from "@/components/team/job-forms";
import Loading from "@/components/team/loading";
import { AddPerson, PersonForms } from "@/components/team/people-forms";
import { Job, loadOffice, Me, TeamMember } from "@/lib/office";

export default function People() {
  return (
    <Suspense fallback={<Loading />}>
      <Team />
    </Suspense>
  );
}

function status(person: TeamMember) {
  if (!person.active) return "Switched off";
  if (person.away) return "Away";
  return person.role === "admin" ? "Admin" : "Staff";
}

async function Team() {
  const [team, me, jobs] = await Promise.all([
    loadOffice<TeamMember[]>("/admin/staff"),
    loadOffice<Me>("/staff/me"),
    loadOffice<Job[]>("/admin/jobs"),
  ]);

  // A job with nobody to do it is worth knowing about before a customer needs it.
  const uncovered = jobs.filter(
    (job) => !team.some((person) => person.active && !person.away && person.job_ids.includes(job.id)),
  );

  return (
    <main className="grid gap-x-12 gap-y-10 p-5 sm:p-8 xl:grid-cols-[1fr_24rem]">
      <div className="min-w-0 space-y-14">
        <section>
          <h1 className="text-4xl font-bold leading-none tracking-tight">People</h1>
          <p className="mt-2.5 max-w-prose">
            Choose who does what. When a customer needs a person, your receptionist gives the request
            to someone who does that job and has the fewest waiting.
          </p>
          {uncovered.length > 0 && (
            <p className="mt-5 max-w-prose rounded-2xl bg-blush px-4 py-3">
              <strong className="font-semibold">Nobody is here for {uncovered.map((job) => job.name).join(", ")}.</strong>{" "}
              Those requests wait for an admin to give them to someone.
            </p>
          )}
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
                  <span className={`rounded-full px-3 text-sm font-semibold leading-6 ${person.active && !person.away ? "bg-gum" : "border border-ink"}`}>
                    {status(person)}
                  </span>
                </div>
                <p className="mt-1.5">
                  {jobs.filter((job) => person.job_ids.includes(job.id)).map((job) => job.name).join(", ") || "No jobs yet"}
                  {person.open_requests > 0 && `. ${person.open_requests} waiting`}
                </p>
                <div className="mt-2"><PersonForms person={person} isMe={person.id === me.id}><WorkForm person={person} jobs={jobs} /></PersonForms></div>
              </li>
            ))}
          </ul>
        </section>

        <section aria-labelledby="jobs-title">
          <h2 id="jobs-title" className="text-xl font-semibold">Jobs</h2>
          <p className="mb-4 mt-1.5 max-w-prose">
            Your receptionist reads these to decide who a customer needs, so say plainly what each one covers.
          </p>
          <ul>
            {jobs.map((job) => (
              <JobForm key={job.id} job={job} />
            ))}
          </ul>
          <h3 className="mb-3 mt-7 font-semibold">Add a job</h3>
          <AddJob />
        </section>
      </div>
      <div><AddPerson jobs={jobs} /></div>
    </main>
  );
}
