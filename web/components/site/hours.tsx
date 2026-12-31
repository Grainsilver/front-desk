import { loadHours } from "@/lib/clinic";

const FIRST = 8;
const LAST = 18;

const toHours = (time: string) => Number(time.slice(0, 2)) + Number(time.slice(3, 5)) / 60;

function clock(time: string) {
  const hours = Number(time.slice(0, 2));
  const minutes = time.slice(3, 5);
  return `${hours % 12 || 12}${minutes === "00" ? "" : `:${minutes}`} ${hours < 12 ? "AM" : "PM"}`;
}

export default async function Hours() {
  const week = await loadHours();

  if (week.length === 0) {
    return <p className="mt-8 text-lg">Ask the front desk when we&apos;re open today.</p>;
  }

  const today = new Date().toLocaleDateString("en-US", {
    weekday: "long",
    timeZone: "America/New_York",
  });

  return (
    <ul className="mt-10 space-y-2">
      {week.map(({ day, opens, closes }) => (
        <li key={day} className="grid grid-cols-[6.5rem_1fr] items-center gap-4 sm:grid-cols-[9rem_1fr]">
          <span className={day === today ? "text-lg font-bold" : "text-lg"}>
            {day === today ? "Today" : day}
          </span>
          <span className="relative block h-12 rounded-full bg-blush">
            {opens && closes ? (
              <span
                className={`absolute inset-y-0 flex items-center justify-between gap-1 whitespace-nowrap rounded-full px-3 text-sm font-semibold sm:px-4 sm:text-base ${
                  day === today ? "bg-berry text-white" : "bg-gum"
                }`}
                style={{
                  left: `${((toHours(opens) - FIRST) / (LAST - FIRST)) * 100}%`,
                  width: `${((toHours(closes) - toHours(opens)) / (LAST - FIRST)) * 100}%`,
                }}
              >
                <span>{clock(opens)}</span>
                <span>{clock(closes)}</span>
              </span>
            ) : (
              <span className="flex h-full items-center px-5">Closed</span>
            )}
          </span>
        </li>
      ))}
    </ul>
  );
}
