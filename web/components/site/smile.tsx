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
              ${service.price_usd}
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

export default async function Smile() {
  return <SmileRow services={await loadServices()} />;
}
