import type { Overview } from "@/lib/office";

const short = (date: string, options: Intl.DateTimeFormatOptions) =>
  new Date(`${date}T12:00:00Z`).toLocaleDateString("en-GB", { ...options, timeZone: "UTC" });

// Rounds the top of the scale up to an even number, so the middle line is a whole number too.
const topOf = (values: number[]) => Math.max(2, Math.ceil(Math.max(...values) / 2) * 2);

export default function DayChart({ days }: { days: Overview["by_day"] }) {
  const top = topOf(days.flatMap((day) => [day.chats, day.visits]));
  const every = days.length > 7 ? 5 : 1;
  const height = (value: number) => `${(value / top) * 100}%`;

  return (
    <figure>
      <figcaption className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1">
        <span className="text-xl font-semibold">Day by day</span>
        <span className="flex gap-4 text-sm">
          <span><i aria-hidden="true" className="mr-1.5 inline-block size-2.5 rounded-sm bg-denim" />Conversations</span>
          <span><i aria-hidden="true" className="mr-1.5 inline-block size-2.5 rounded-sm bg-berry" />Visits booked</span>
        </span>
      </figcaption>

      <div aria-hidden="true" className="mt-5 grid grid-cols-[1.5rem_1fr]">
        <div className="relative h-56 text-sm">
          {[top, top / 2, 0].map((value) => (
            <span key={value} className="absolute -translate-y-1/2" style={{ top: `${100 - (value / top) * 100}%` }}>
              {value}
            </span>
          ))}
        </div>
        <div className="relative flex h-56 border-b border-ink/40">
          <span className="absolute inset-x-0 top-0 border-t border-ink/10" />
          <span className="absolute inset-x-0 top-1/2 border-t border-ink/10" />
          {days.map((day, index) => (
            <div key={day.date} className="group relative flex flex-1 items-end justify-center gap-0.5 hover:bg-blush">
              <span className="w-[32%] max-w-5 rounded-t bg-denim" style={{ height: height(day.chats) }} />
              <span className="w-[32%] max-w-5 rounded-t bg-berry" style={{ height: height(day.visits) }} />
              <span
                className={`pointer-events-none absolute top-1 z-10 hidden whitespace-nowrap rounded-xl bg-ink px-3 py-1.5 text-sm text-white group-hover:block ${
                  index < days.length / 2 ? "left-0" : "right-0"
                }`}
              >
                <b className="font-semibold">{short(day.date, { weekday: "short", day: "numeric", month: "short" })}</b>
                <br />
                {day.chats} conversations, {day.visits} visits booked
              </span>
            </div>
          ))}
        </div>
        <span />
        <div className="flex pt-1.5 text-sm">
          {days.map((day, index) => (
            <span key={day.date} className="relative h-5 flex-1 text-center">
              {(days.length - 1 - index) % every === 0 && (
                <span className="absolute left-1/2 -translate-x-1/2 whitespace-nowrap">
                  {short(day.date, every === 1 ? { weekday: "short" } : { day: "numeric", month: "short" })}
                </span>
              )}
            </span>
          ))}
        </div>
      </div>

      <details className="mt-4">
        <summary className="cursor-pointer underline underline-offset-4">See the numbers</summary>
        <table className="mt-3 w-full max-w-md text-left">
          <thead>
            <tr><th className="py-1">Day</th><th>Conversations</th><th>Visits booked</th></tr>
          </thead>
          <tbody>
            {days.map((day) => (
              <tr key={day.date} className="border-t border-ink/15">
                <td className="py-1">{short(day.date, { weekday: "short", day: "numeric", month: "short" })}</td>
                <td>{day.chats}</td>
                <td>{day.visits}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </details>
    </figure>
  );
}
