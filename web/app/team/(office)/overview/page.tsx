import Link from "next/link";
import { Suspense } from "react";
import DayChart from "@/components/team/day-chart";
import Loading from "@/components/team/loading";
import { loadOffice, Overview } from "@/lib/office";
import { sentence } from "@/lib/words";

const dollars = (value: number) => `$${value.toLocaleString("en-US")}`;
const some = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;

export default function OverviewPage({ searchParams }: PageProps<"/team/overview">) {
  return (
    <Suspense fallback={<Loading />}>
      <Numbers searchParams={searchParams} />
    </Suspense>
  );
}

async function Numbers({ searchParams }: Pick<PageProps<"/team/overview">, "searchParams">) {
  const { days } = await searchParams;
  const data = await loadOffice<Overview>(`/admin/overview?days=${days === "30" ? 30 : 7}`);

  const visits = data.services.reduce((sum, service) => sum + service.visits, 0);
  const value = data.services.reduce((sum, service) => sum + service.value_usd, 0);
  const people = (...statuses: string[]) =>
    data.leads.filter(({ status }) => statuses.includes(status)).reduce((sum, lead) => sum + lead.people, 0);

  const leadRows = [
    { label: "To follow up", count: people("new", "contacted"), show: "open" },
    { label: "Booked", count: people("booked"), show: "booked" },
    { label: "Lost", count: people("lost"), show: "lost" },
  ];

  return (
    <main className="p-5 sm:p-8">
      <section className="rounded-[2rem] bg-gum p-6 sm:p-9">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h1 className="text-xl font-semibold">Last {data.days} days</h1>
          <nav aria-label="Period" className="flex gap-2">
            {[7, 30].map((length) => (
              <Link
                key={length}
                href={`/team/overview?days=${length}`}
                aria-current={length === data.days ? "true" : undefined}
                className="rounded-full border-2 border-ink px-4 py-1 font-semibold aria-[current=true]:bg-ink aria-[current=true]:text-white"
              >
                {length} days
              </Link>
            ))}
          </nav>
        </div>
        <p className="mt-8 max-w-[16ch] text-5xl font-bold leading-[0.98] tracking-tight sm:text-7xl">
          {some(visits, "visit", "visits")} booked, worth {dollars(value)}
        </p>
        <p className="mt-6 max-w-prose text-lg">
          {visits > 0 && `Your receptionist booked ${data.visits_by_receptionist} of them. `}
          {some(data.chats, "conversation", "conversations")} came in.{" "}
          {data.chats > 0 && `${data.chats_while_closed} started while the clinic was closed.`}
        </p>
      </section>

      <div className="mt-10 grid gap-x-12 gap-y-12 xl:grid-cols-[1fr_22rem]">
        <DayChart days={data.by_day} />

        <div className="space-y-10">
          <section aria-labelledby="leads-title">
            <h2 id="leads-title" className="mb-2 text-xl font-semibold">Leads</h2>
            <ul>
              {leadRows.map(({ label, count, show }) => (
                <li key={show} className="border-t border-ink/15">
                  <Link href={`/team/leads?show=${show}`} className="flex justify-between py-2.5 hover:bg-blush">
                    <span>{label}</span>
                    <strong className="font-semibold">{count}</strong>
                  </Link>
                </li>
              ))}
              <li className="border-t border-ink/15">
                <Link href="/team/call-backs" className="flex justify-between py-2.5 hover:bg-blush">
                  <span>Waiting for a call right now</span>
                  <strong className="font-semibold">{data.waiting_for_call}</strong>
                </Link>
              </li>
            </ul>
          </section>

          <section aria-labelledby="services-title">
            <h2 id="services-title" className="mb-2 text-xl font-semibold">What people booked</h2>
            <ul>
              {data.services.map((service) => (
                <li key={service.name} className="flex justify-between border-t border-ink/15 py-2.5">
                  <span>{sentence(service.name)}, {some(service.visits, "visit", "visits")}</span>
                  <strong className="font-semibold">{dollars(service.value_usd)}</strong>
                </li>
              ))}
            </ul>
            <p className="mt-2 text-sm">Worth is the list price of visits booked and not cancelled.</p>
          </section>
        </div>
      </div>
    </main>
  );
}
