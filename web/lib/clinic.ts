const BACKEND_URL = process.env.BACKEND_URL ?? "http://127.0.0.1:8080";

export type Service = { id: number; name: string; price_usd: number; duration_minutes: number };
export type Day = { day: string; opens?: string; closes?: string; closed?: boolean };

// Everything here comes from the clinic's database each time the page loads.
async function load<T>(path: string): Promise<T[]> {
  try {
    const response = await fetch(`${BACKEND_URL}${path}`, {
      cache: "no-store",
      signal: AbortSignal.timeout(8_000),
    });
    return response.ok ? await response.json() : [];
  } catch {
    return [];
  }
}

export const loadServices = () => load<Service>("/services");
export const loadHours = () => load<Day>("/hours");
