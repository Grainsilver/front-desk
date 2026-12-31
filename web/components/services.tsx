const BACKEND_URL = process.env.BACKEND_URL ?? "http://127.0.0.1:8080";

type Service = { id: number; name: string; price_usd: number; duration_minutes: number };

// Prices come from the clinic's database each time the page loads.
async function loadServices(): Promise<Service[]> {
  try {
    const response = await fetch(`${BACKEND_URL}/services`, {
      cache: "no-store",
      signal: AbortSignal.timeout(8_000),
    });
    return response.ok ? await response.json() : [];
  } catch {
    return [];
  }
}

export default async function Services() {
  const services = await loadServices();

  if (services.length === 0) {
    return <p className="mt-2">We can&apos;t show prices right now. Please refresh the page.</p>;
  }

  return (
    <ul className="mt-2 max-w-md divide-y divide-ink/25 border-y border-ink/25">
      {services.map((service) => (
        <li key={service.id} className="flex items-baseline justify-between gap-4 py-3">
          <span>
            <span className="capitalize">{service.name}</span>{" "}
            <span className="text-sm">({service.duration_minutes} minutes)</span>
          </span>
          <span className="text-lg font-semibold tabular-nums">${service.price_usd}</span>
        </li>
      ))}
    </ul>
  );
}