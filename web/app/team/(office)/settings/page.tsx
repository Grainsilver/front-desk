import { Suspense } from "react";
import Loading from "@/components/team/loading";
import { AddService, FactsForm, HoursForm, ServiceForm } from "@/components/team/settings-forms";
import { loadOffice, Settings } from "@/lib/office";

export default function SettingsPage() {
  return (
    <Suspense fallback={<Loading />}>
      <Forms />
    </Suspense>
  );
}

async function Forms() {
  const { services, hours, facts } = await loadOffice<Settings>("/admin/settings");

  return (
    <main className="p-5 sm:p-8">
      <h1 className="text-4xl font-bold leading-none tracking-tight">Settings</h1>
      <p className="mt-2.5 max-w-prose">
        Your website and your receptionist use changes straight away. Visits already booked keep their
        time and price.
      </p>

      <div className="mt-9 grid gap-x-12 gap-y-12 xl:grid-cols-[1fr_26rem]">
        <div className="min-w-0 space-y-12">
          <section aria-labelledby="services-title">
            <h2 id="services-title" className="mb-3 text-xl font-semibold">Services and prices</h2>
            {services.map((service) => (
              <ServiceForm key={service.id} service={service} />
            ))}
            <h3 className="mb-3 mt-7 font-semibold">Add a service</h3>
            <AddService />
          </section>

          <section aria-labelledby="hours-title" className="max-w-2xl">
            <h2 id="hours-title" className="mb-3 text-xl font-semibold">Opening hours</h2>
            <HoursForm hours={hours} />
          </section>
        </div>

        <section className="self-start rounded-[1.75rem] bg-blush p-5 sm:p-7">
          <h2 id="facts-title" className="text-xl font-semibold">What your receptionist should know</h2>
          <p className="mb-4 mt-1.5">
            Write it the way you&apos;d tell a new colleague: parking, insurance, what to bring. Customers
            can hear anything you put here.
          </p>
          <FactsForm facts={facts} />
        </section>
      </div>
    </main>
  );
}
