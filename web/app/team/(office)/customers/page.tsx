import Form from "next/form";
import Link from "next/link";
import { Suspense } from "react";
import Loading from "@/components/team/loading";
import { Customer, loadOffice } from "@/lib/office";
import { phone, visitTime } from "@/lib/words";

export default function Customers({ searchParams }: PageProps<"/team/customers">) {
  return (
    <Suspense fallback={<Loading />}>
      <CustomerList searchParams={searchParams} />
    </Suspense>
  );
}

async function CustomerList({ searchParams }: Pick<PageProps<"/team/customers">, "searchParams">) {
  const { search } = await searchParams;
  const words = typeof search === "string" ? search.trim() : "";
  const { customers, timezone } = await loadOffice<{ timezone: string; customers: Customer[] }>(
    `/office/customers?search=${encodeURIComponent(words)}`,
  );

  return (
    <main className="max-w-5xl p-5 sm:p-8">
      <h1 className="text-4xl font-bold leading-none tracking-tight">Customers</h1>
      <p className="mt-2.5">Everyone who has booked a visit.</p>

      <Form action="/team/customers" className="my-7 flex max-w-lg gap-2" role="search">
        <input
          key={words}
          name="search"
          type="search"
          defaultValue={words}
          aria-label="Search by name or phone"
          placeholder="Name or phone number"
          className="min-w-0 flex-1 rounded-full bg-blush px-5 py-2.5 placeholder:text-ink/70"
        />
        <button className="rounded-full border-2 border-ink px-5 font-semibold hover:bg-ink hover:text-white">
          Search
        </button>
      </Form>

      {customers.length === 0 ? (
        <p className="text-lg">
          {words ? `Nobody matches “${words}”.` : "No customers yet. They appear after their first booking."}
        </p>
      ) : (
        <ul className="border-b border-ink/15">
          {customers.map((customer) => (
            <li key={customer.id} className="border-t border-ink/15">
              <Link
                href={`/team/customers/${customer.id}`}
                className="grid gap-x-6 px-2 py-3.5 hover:bg-blush sm:grid-cols-[1.2fr_1fr_1.6fr]"
              >
                <strong className="font-semibold">{customer.full_name}</strong>
                <span>{phone(customer.phone)}</span>
                <span>
                  {customer.next_visit
                    ? `Next: ${visitTime(customer.next_visit, timezone)}`
                    : customer.last_visit
                      ? `Last: ${visitTime(customer.last_visit, timezone)}`
                      : "No visits booked"}
                </span>
              </Link>
            </li>
          ))}
        </ul>
      )}
    </main>
  );
}
