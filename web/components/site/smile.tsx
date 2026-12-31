import AskButton from "@/components/ask-button";
import { loadServices, Service } from "@/lib/clinic";

// The services, as a row of teeth. The outer teeth are only there to make the smile.
export function SmileRow({ services = [] }: { services?: Service[] }) {
  const front = services.length > 0 ? services : [null, null, null];

  return (
    <div className="smile">
      <span className="tooth tooth-back" />
      <span className="tooth tooth-side" />
      {front.map((service, index) =>
        service ? (
          <AskButton
            key={service.id}
            question={`Tell me about a ${service.name}`}
            className="tooth tooth-front"
          >
            <span className="block text-lg font-semibold capitalize sm:text-2xl">{service.name}</span>
            <span className="block text-3xl font-bold tracking-tight sm:text-6xl">
              ${service.price_usd.toLocaleString("en-US")}
            </span>
            <span className="block text-sm sm:text-base">{service.duration_minutes} minutes</span>
          </AskButton>
        ) : (
          <span key={index} className="tooth tooth-front" />
        ),
      )}
      <span className="tooth tooth-side" />
      <span className="tooth tooth-back" />
    </div>
  );
}

const TEETH = 3;

export default async function Smile() {
  return <SmileRow services={(await loadServices()).slice(0, TEETH)} />;
}

// Any services that don't fit in the smile.
export async function MoreServices() {
  const more = (await loadServices()).slice(TEETH);
  if (more.length === 0) return null;

  return (
    <ul className="mt-6 grid gap-x-12 sm:grid-cols-2 md:col-span-2">
      {more.map((service) => (
        <li key={service.id} className="border-t border-white/30">
          <AskButton
            question={`Tell me about a ${service.name}`}
            className="flex w-full items-baseline justify-between gap-4 py-4 text-left text-lg hover:text-gum"
          >
            <span>
              <strong className="mr-2 text-2xl font-semibold capitalize">{service.name}</strong>
              <span className="whitespace-nowrap">{service.duration_minutes} minutes</span>
            </span>
            <strong className="text-2xl font-bold">${service.price_usd.toLocaleString("en-US")}</strong>
          </AskButton>
        </li>
      ))}
    </ul>
  );
}
