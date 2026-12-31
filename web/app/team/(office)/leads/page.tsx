import Link from "next/link";
import { Suspense } from "react";
import LeadCard from "@/components/team/lead-card";
import Loading from "@/components/team/loading";
import { Lead, loadOffice } from "@/lib/office";
import { when } from "@/lib/words";

const VIEWS = [
  { key: "open", label: "To follow up", has: ["new", "contacted"] },
  { key: "booked", label: "Booked", has: ["booked"] },
  { key: "lost", label: "Lost", has: ["lost"] },
];

export default function Leads({ searchParams }: PageProps<"/team/leads">) {
  return (
    <Suspense fallback={<Loading />}>
      <LeadList searchParams={searchParams} />
    </Suspense>
  );
}

async function LeadList({ searchParams }: Pick<PageProps<"/team/leads">, "searchParams">) {
  const { show } = await searchParams;
  const data = await loadOffice<{ timezone: string; leads: Lead[] }>("/office/leads");
  if (!data) return null;

  const view = VIEWS.find(({ key }) => key === show) ?? VIEWS[0];
  const inView = (has: string[]) => data.leads.filter((lead) => has.includes(lead.status));
  const leads = inView(view.has);

  return (
    <main className="max-w-5xl p-5 sm:p-8">
      <h1 className="text-4xl font-bold leading-none tracking-tight">Leads</h1>
      <p className="mt-2.5 max-w-prose">
        Everyone who left their name and number with your receptionist, saved automatically.
      </p>

      <nav aria-label="Which leads" className="my-7 flex flex-wrap gap-2">
        {VIEWS.map(({ key, label, has }) => (
          <Link
            key={key}
            href={`/team/leads?show=${key}`}
            aria-current={key === view.key ? "true" : undefined}
            className="rounded-full border-2 border-ink px-4 py-1 font-semibold aria-[current=true]:bg-ink aria-[current=true]:text-white"
          >
            {label} ({inView(has).length})
          </Link>
        ))}
      </nav>

      {leads.length === 0 ? (
        <p className="text-lg">
          {view.key === "open"
            ? "Nobody to follow up. New leads appear here as people write in."
            : "Nobody here yet."}
        </p>
      ) : (
        <ul className="border-b border-ink/15">
          {leads.map((lead) => (
            <LeadCard key={lead.id} lead={lead} asked={when(lead.created_at, data.timezone)} />
          ))}
        </ul>
      )}
    </main>
  );
}
