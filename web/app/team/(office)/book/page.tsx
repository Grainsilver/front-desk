import Form from "next/form";
import { Suspense } from "react";
import BookingForm from "@/components/team/booking-form";
import Loading from "@/components/team/loading";
import { CustomerView, Day, findOffice, loadOffice } from "@/lib/office";
import { clock, longDate, sentence } from "@/lib/words";

type Service = { id: number; name: string; price_usd: number; duration_minutes: number };
type Search = Pick<PageProps<"/team/book">, "searchParams">;

const field = "mt-1.5 block rounded-xl bg-blush px-4 py-2.5 font-normal";

export default function Book({ searchParams }: PageProps<"/team/book">) {
  return (
    <Suspense fallback={<Loading />}>
      <Booking searchParams={searchParams} />
    </Suspense>
  );
}

async function Booking({ searchParams }: Search) {
  const wanted = await searchParams;
  const customerId = typeof wanted.customer === "string" && /^\d{1,15}$/.test(wanted.customer) ? wanted.customer : "";

  const [services, { today, timezone }, known] = await Promise.all([
    loadOffice<Service[]>("/services"),
    loadOffice<Day>("/office/day"),
    customerId ? findOffice<CustomerView>(`/office/customers/${customerId}`) : null,
  ]);

  const service = services.find(({ name }) => name === wanted.service) ?? services[0];
  const asked = typeof wanted.date === "string" && /^\d{4}-\d{2}-\d{2}$/.test(wanted.date) ? wanted.date : today;
  const date = asked < today ? today : asked;
  const { slots } = await loadOffice<{ slots: string[] }>(
    `/availability?service=${encodeURIComponent(service.name)}&date=${date}`,
  );

  return (
    <main className="max-w-3xl p-5 sm:p-8">
      <h1 className="text-4xl font-bold leading-none tracking-tight">Book a visit</h1>
      <p className="mt-2.5">For people who phone or walk in.</p>

      <Form action="/team/book" className="mt-8 flex flex-wrap items-end gap-4">
        {customerId && <input type="hidden" name="customer" value={customerId} />}
        <label className="font-semibold">
          Service
          <select key={service.name} name="service" defaultValue={service.name} className={field}>
            {services.map(({ name, price_usd, duration_minutes }) => (
              <option key={name} value={name}>
                {sentence(name)}, ${price_usd}, {duration_minutes} minutes
              </option>
            ))}
          </select>
        </label>
        <label className="font-semibold">
          Day
          <input key={date} name="date" type="date" min={today} defaultValue={date} required className={field} />
        </label>
        <button className="rounded-full border-2 border-ink px-5 py-2 font-semibold hover:bg-ink hover:text-white">
          Show free times
        </button>
      </Form>

      {slots.length === 0 ? (
        <p className="mt-9 text-lg">Nothing is free for a {service.name} on {longDate(date)}. Try another day.</p>
      ) : (
        <BookingForm
          key={`${service.name} ${date}`}
          service={service.name}
          date={date}
          slots={slots.map((slot) => ({ value: slot, label: clock(slot, timezone) }))}
          customer={known?.customer}
        />
      )}
    </main>
  );
}
