import Link from "next/link";
import { Suspense } from "react";
import Loading from "@/components/team/loading";
import { loadOffice, Visit, Week } from "@/lib/office";
import { clock, hourLabel, hoursInto, plainHour, shiftDate } from "@/lib/words";

const HOUR_HEIGHT = 5.5; // rem
const step = "rounded-full border-2 border-ink px-4 py-1 font-semibold hover:bg-ink hover:text-white";

const dayName = (date: string, options: Intl.DateTimeFormatOptions) =>
  new Date(`${date}T12:00:00Z`).toLocaleDateString("en-GB", { ...options, timeZone: "UTC" });

export default function Calendar({ searchParams }: PageProps<"/team/calendar">) {
  return (
    <Suspense fallback={<Loading />}>
      <WeekPage searchParams={searchParams} />
    </Suspense>
  );
}

async function WeekPage({ searchParams }: Pick<PageProps<"/team/calendar">, "searchParams">) {
  const { date } = await searchParams;
  const wanted = typeof date === "string" && /^\d{4}-\d{2}-\d{2}$/.test(date) ? `?date=${date}` : "";
  const week = await loadOffice<Week>(`/office/week${wanted}`);

  const monday = week.days[0].date;
  const sunday = week.days[6].date;
  const isThisWeek = monday <= week.today && week.today <= sunday;
  const total = week.days.reduce((sum, day) => sum + day.visits.length, 0);

  return (
    <main className="p-5 sm:p-8">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-4xl font-bold leading-none tracking-tight">
            {dayName(monday, { day: "numeric", month: "short" })} to{" "}
            {dayName(sunday, { day: "numeric", month: "short" })}
          </h1>
          <p className="mt-2.5">{total === 1 ? "1 visit" : `${total || "No"} visits`} this week.</p>
        </div>
        <nav aria-label="Change week" className="flex flex-wrap gap-2">
          <Link href="/team/book" className="rounded-full border-2 border-berry bg-berry px-4 py-1 font-semibold text-white">
            Book a visit
          </Link>
          <Link href={`/team/calendar?date=${shiftDate(monday, -7)}`} className={step}>Earlier</Link>
          {!isThisWeek && <Link href="/team/calendar" className={step}>This week</Link>}
          <Link href={`/team/calendar?date=${shiftDate(monday, 7)}`} className={step}>Later</Link>
        </nav>
      </div>

      <Grid week={week} />
      <List week={week} />
    </main>
  );
}

// Seven columns, for screens wide enough to hold them.
function Grid({ week }: { week: Week }) {
  const { timezone } = week;
  const starts = week.days.flatMap((day) => [
    ...(day.opens ? [plainHour(day.opens)] : []),
    ...day.visits.map((visit) => hoursInto(visit.starts_at, timezone)),
  ]);
  const ends = week.days.flatMap((day) => [
    ...(day.closes ? [plainHour(day.closes)] : []),
    ...day.visits.map((visit) => hoursInto(visit.ends_at, timezone)),
  ]);
  const first = Math.floor(Math.min(...starts, 9));
  const last = Math.ceil(Math.max(...ends, 17));
  const at = (hour: number) => `${(hour - first) * HOUR_HEIGHT}rem`;
  const hours = Array.from({ length: last - first + 1 }, (_, index) => first + index);
  const now = hoursInto(week.now, timezone);

  return (
    <div className="mt-8 hidden grid-cols-[3.5rem_repeat(7,minmax(0,1fr))] lg:grid">
      <span />
      {week.days.map((day) => (
        <Link
          key={day.date}
          href={`/team?date=${day.date}`}
          className={`mx-0.5 mb-3 rounded-xl px-2 py-1.5 text-center ${
            day.date === week.today ? "bg-ink font-semibold text-white" : "hover:bg-blush"
          }`}
        >
          {dayName(day.date, { weekday: "short", day: "numeric" })}
        </Link>
      ))}

      <div className="relative" style={{ height: at(last) }}>
        {hours.map((hour) => (
          <span key={hour} className="absolute -translate-y-1/2 text-sm" style={{ top: at(hour) }}>
            {hourLabel(hour)}
          </span>
        ))}
      </div>
      {week.days.map((day) => (
        <div key={day.date} className="relative border-l border-ink/15" style={{ height: at(last) }}>
          {/* White is open, shaded is closed. */}
          <div className="absolute inset-0 bg-blush" />
          {day.opens && day.closes && (
            <div
              className="absolute inset-x-0 bg-white"
              style={{ top: at(plainHour(day.opens)), bottom: `calc(${at(last)} - ${at(plainHour(day.closes))})` }}
            />
          )}
          {hours.map((hour) => (
            <span key={hour} className="absolute inset-x-0 border-t border-ink/10" style={{ top: at(hour) }} />
          ))}
          {day.visits.map((visit) => (
            <GridVisit key={visit.id} visit={visit} timezone={timezone} at={at} />
          ))}
          {day.date === week.today && now >= first && now <= last && (
            <span className="absolute inset-x-0 border-t-[3px] border-berry" style={{ top: at(now) }} />
          )}
        </div>
      ))}
    </div>
  );
}

function GridVisit({ visit, timezone, at }: { visit: Visit; timezone: string; at: (hour: number) => string }) {
  const start = hoursInto(visit.starts_at, timezone);
  const length = (Date.parse(visit.ends_at) - Date.parse(visit.starts_at)) / 3_600_000;

  return (
    <Link
      href={`/team/customers/${visit.customer_id}`}
      title={`${visit.customer}, ${visit.service}, ${clock(visit.starts_at, timezone)} to ${clock(visit.ends_at, timezone)}`}
      className="absolute inset-x-0.5 overflow-hidden rounded-xl bg-gum px-2 py-0.5 text-sm leading-tight hover:outline-2 hover:outline-ink"
      style={{ top: at(start), height: `calc(${length * HOUR_HEIGHT}rem - 2px)` }}
    >
      <strong className="block truncate font-semibold">{visit.customer}</strong>
      <span className="block truncate">{clock(visit.starts_at, timezone)} {visit.service}</span>
    </Link>
  );
}

// The same week as a list, for phones.
function List({ week }: { week: Week }) {
  return (
    <ol className="mt-7 lg:hidden">
      {week.days.map((day) => (
        <li key={day.date} className="border-t border-ink/15 py-4">
          <h2 className="font-semibold">
            {dayName(day.date, { weekday: "long", day: "numeric", month: "long" })}
            {day.date === week.today && ", today"}
          </h2>
          {day.visits.length === 0 ? (
            <p>{day.opens ? "No visits" : "Closed"}</p>
          ) : (
            <ul className="mt-2 space-y-1.5">
              {day.visits.map((visit) => (
                <li key={visit.id}>
                  <Link
                    href={`/team/customers/${visit.customer_id}`}
                    className="flex justify-between gap-3 rounded-2xl bg-gum px-4 py-2.5"
                  >
                    <span className="truncate">
                      <strong className="font-semibold">{visit.customer}</strong> {visit.service}
                    </span>
                    <span className="shrink-0">{clock(visit.starts_at, week.timezone)}</span>
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </li>
      ))}
    </ol>
  );
}
