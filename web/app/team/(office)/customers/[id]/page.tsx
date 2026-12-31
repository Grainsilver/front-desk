import Link from "next/link";
import { notFound } from "next/navigation";
import { Suspense } from "react";
import CancelVisit from "@/components/team/cancel-visit";
import Loading from "@/components/team/loading";
import { CustomerView, findOffice } from "@/lib/office";
import { channelName, phone, sentence, visitTime, when } from "@/lib/words";

type Params = Pick<PageProps<"/team/customers/[id]">, "params">;

export default function CustomerPage({ params }: Params) {
  return (
    <Suspense fallback={<Loading />}>
      <Details params={params} />
    </Suspense>
  );
}

async function Details({ params }: Params) {
  const { id } = await params;
  const view = /^\d{1,15}$/.test(id) ? await findOffice<CustomerView>(`/office/customers/${id}`) : null;
  if (!view) notFound();

  const { customer, visits, chats, timezone } = view;
  // Soonest first for what's coming, latest first for what's past.
  const upcoming = visits.filter((v) => v.is_upcoming && v.status === "booked").reverse();
  const past = visits.filter((v) => !v.is_upcoming || v.status === "cancelled");

  return (
    <main className="max-w-5xl p-5 sm:p-8">
      <Link href="/team/customers" className="underline underline-offset-4">All customers</Link>
      <div className="mt-4 flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-4xl font-bold leading-none tracking-tight">{customer.full_name}</h1>
          <a href={`tel:${customer.phone}`} className="mt-2.5 inline-block underline underline-offset-4">
            {phone(customer.phone)}
          </a>
        </div>
        <Link
          href={`/team/book?customer=${customer.id}`}
          className="rounded-full bg-berry px-5 py-2 font-semibold text-white"
        >
          Book a visit
        </Link>
      </div>

      <section aria-labelledby="next-title" className="mt-9 rounded-[1.75rem] bg-blush p-5 sm:p-7">
        <h2 id="next-title" className="text-xl font-semibold">Coming up</h2>
        {upcoming.length === 0 ? (
          <p className="mt-2">Nothing booked.</p>
        ) : (
          <ul className="mt-2 divide-y divide-gum">
            {upcoming.map((visit) => (
              <li key={visit.id} className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 py-3 last:pb-0">
                <span>
                  <strong className="font-semibold">{sentence(visit.service)}</strong>,{" "}
                  {visitTime(visit.starts_at, timezone)}
                  <br />
                  <span className="text-sm">Booked by {visit.booked_by ?? "your receptionist"}</span>
                </span>
                <CancelVisit id={visit.id} phone={customer.phone} />
              </li>
            ))}
          </ul>
        )}
      </section>

      <div className="mt-10 grid gap-10 md:grid-cols-2">
        <section aria-labelledby="past-title">
          <h2 id="past-title" className="mb-2 text-xl font-semibold">Before</h2>
          {past.length === 0 ? (
            <p>No past visits.</p>
          ) : (
            <ul>
              {past.map((visit) => (
                <li key={visit.id} className="border-t border-ink/15 py-2.5">
                  {sentence(visit.service)}, {visitTime(visit.starts_at, timezone)}
                  {visit.status === "cancelled" && <strong className="font-semibold"> (cancelled)</strong>}
                </li>
              ))}
            </ul>
          )}
        </section>

        <section aria-labelledby="chats-title">
          <h2 id="chats-title" className="mb-2 text-xl font-semibold">Conversations with your receptionist</h2>
          {chats.length === 0 ? (
            <p>None yet.</p>
          ) : (
            <ul>
              {chats.map((chat) => (
                <li key={chat.id} className="border-t border-ink/15">
                  <Link href={`/team/conversations/${chat.id}`} className="block py-2.5 hover:bg-blush">
                    {channelName(chat.channel)}, {when(chat.started_at, timezone)}
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </section>
      </div>
    </main>
  );
}
