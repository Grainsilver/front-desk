import Link from "next/link";
import { Suspense } from "react";
import Loading from "@/components/team/loading";
import RequestCard from "@/components/team/request-card";
import Timeline from "@/components/team/timeline";
import { Day, loadOffice } from "@/lib/office";
import { describeStep, longDate, shiftDate, when } from "@/lib/words";

const count = (number: number, one: string, many: string) =>
  number === 0 ? `No ${many}` : number === 1 ? `1 ${one}` : `${number} ${many}`;

const step = "rounded-full border-2 border-ink px-4 py-1 font-semibold hover:bg-ink hover:text-white";

export default function Today({ searchParams }: PageProps<"/team">) {
  return (
    <Suspense fallback={<Loading />}>
      <DayPage searchParams={searchParams} />
    </Suspense>
  );
}

async function DayPage({ searchParams }: Pick<PageProps<"/team">, "searchParams">) {
  const { date } = await searchParams;
  const wanted = typeof date === "string" && /^\d{4}-\d{2}-\d{2}$/.test(date) ? `?date=${date}` : "";
  const day = await loadOffice<Day>(`/office/day${wanted}`);

  const waiting = day.handoffs.length;

  return (
    <main className="grid gap-x-10 gap-y-12 p-5 sm:p-8 xl:grid-cols-[1fr_23rem]">
      <section aria-labelledby="day-title" className="min-w-0">
        <div className="flex flex-wrap items-end justify-between gap-4">
          <div>
            <h1 id="day-title" className="text-4xl font-bold leading-none tracking-tight">
              {longDate(day.date)}
            </h1>
            <p className="mt-2.5">
              {count(day.visits.length, "visit", "visits")}.{" "}
              {waiting === 0
                ? `Nobody is waiting ${day.sees_everything ? "for a call" : "for you"}.`
                : `${waiting} ${waiting === 1 ? "person is" : "people are"} waiting ${
                    day.sees_everything ? "for a call" : "for you"
                  }.`}
            </p>
          </div>
          <nav aria-label="Change day" className="flex flex-wrap gap-2">
            <Link href={`/team/book?date=${day.date}`} className="rounded-full border-2 border-berry bg-berry px-4 py-1 font-semibold text-white">
              Book a visit
            </Link>
            <Link href={`/team?date=${shiftDate(day.date, -1)}`} className={step}>Earlier</Link>
            {day.date !== day.today && <Link href="/team" className={step}>Today</Link>}
            <Link href={`/team?date=${shiftDate(day.date, 1)}`} className={step}>Later</Link>
          </nav>
        </div>
        <Timeline day={day} />
      </section>

      <aside className="min-w-0 space-y-10">
        <section aria-labelledby="calls-title" className="rounded-[1.75rem] bg-blush p-5 sm:p-6">
          <h2 id="calls-title" className="mb-3 text-xl font-semibold">{day.sees_everything ? "Waiting for a call back" : "Your requests"}</h2>
          {waiting === 0 ? (
            <p>Nobody right now. When a customer needs a person, they show up here.</p>
          ) : (
            <ul className="divide-y divide-gum">
              {day.handoffs.map((person) => (
                <RequestCard key={person.id} request={person} timeZone={day.timezone} showsWho={day.sees_everything} />
              ))}
            </ul>
          )}
        </section>

        <section aria-labelledby="activity-title">
          <h2 id="activity-title" className="mb-2 text-xl font-semibold">
            What your receptionist did
          </h2>
          {day.activity.length === 0 ? (
            <p>Nothing yet. Bookings and changes will appear here as they happen.</p>
          ) : (
            <ol>
              {day.activity.map((item) => (
                <li key={item.id} className="border-t border-ink/15">
                  <Link
                    href={`/team/conversations/${item.conversation_id}`}
                    className="grid grid-cols-[4.5rem_1fr] gap-2 py-2.5 hover:bg-blush"
                  >
                    <span className="text-sm leading-6">{when(item.created_at, day.timezone)}</span>
                    <span>
                      {item.succeeded ? describeStep(item).title : "Turned down a time that was taken"}
                    </span>
                  </Link>
                </li>
              ))}
            </ol>
          )}
        </section>
      </aside>
    </main>
  );
}
