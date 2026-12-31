import type { Day } from "@/lib/office";
import { clock, phone } from "@/lib/words";

const HOUR_HEIGHT = 5; // rem

// Hours since midnight in the clinic's time zone, so 2:30 PM is 14.5.
function hoursInto(time: string, timeZone: string) {
  const [hours, minutes] = new Date(time)
    .toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit", timeZone })
    .split(":")
    .map(Number);
  return hours + minutes / 60;
}

const plain = (time: string) => Number(time.slice(0, 2)) + Number(time.slice(3, 5)) / 60;
const label = (hour: number) => `${hour % 12 || 12} ${hour % 24 < 12 ? "AM" : "PM"}`;

// The day, laid out like the pages of an appointment book.
export default function Timeline({ day }: { day: Day }) {
  const { visits, opens, closes, timezone } = day;

  if (!opens && visits.length === 0) {
    return <p className="mt-8 text-lg">The clinic is closed on this day.</p>;
  }

  const visitTimes = visits.map((visit) => {
    const start = hoursInto(visit.starts_at, timezone);
    const length = (Date.parse(visit.ends_at) - Date.parse(visit.starts_at)) / 3_600_000;
    return { visit, start, end: start + length };
  });

  const first = Math.floor(Math.min(opens ? plain(opens) : 24, ...visitTimes.map((v) => v.start)));
  const last = Math.ceil(Math.max(closes ? plain(closes) : 0, ...visitTimes.map((v) => v.end)));
  const now = day.date === day.today ? hoursInto(day.now, timezone) : -1;
  const at = (hour: number) => `${(hour - first) * HOUR_HEIGHT}rem`;

  return (
    <div className="relative mb-6 mt-9" style={{ height: at(last) }}>
      {Array.from({ length: last - first + 1 }, (_, index) => first + index).map((hour) => (
        <div key={hour} className="absolute inset-x-0 border-t border-ink/15" style={{ top: at(hour) }}>
          {/* The hour makes way when the "Now" label needs its spot. */}
          {Math.abs(hour - now) > 0.28 && (
            <span className="relative -top-3 bg-white pr-2 text-sm">{label(hour)}</span>
          )}
        </div>
      ))}

      <ol>
        {visitTimes.map(({ visit, start, end }) => (
          <li
            key={visit.id}
            className="absolute left-16 right-0 flex items-baseline justify-between gap-x-4 overflow-hidden rounded-2xl bg-gum px-4 py-1.5"
            style={{ top: at(start), height: `calc(${(end - start) * HOUR_HEIGHT}rem - 3px)` }}
          >
            <span className="truncate">
              <strong className="font-semibold">{visit.customer}</strong> {visit.service}
              <span className="hidden text-sm sm:inline"> {phone(visit.phone)}</span>
            </span>
            <span className="shrink-0 text-sm">
              {clock(visit.starts_at, timezone)}
              <span className="hidden sm:inline"> to {clock(visit.ends_at, timezone)}</span>
            </span>
          </li>
        ))}
      </ol>

      {now >= first && now <= last && (
        <div className="absolute left-14 right-0 border-t-[3px] border-berry" style={{ top: at(now) }}>
          <span className="absolute -left-14 -top-3 rounded-full bg-berry px-2 text-xs font-semibold leading-5 text-white">
            Now
          </span>
        </div>
      )}
    </div>
  );
}
