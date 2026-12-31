import type { Document, Step } from "@/lib/office";

// Turns what the server stores into words a clinic owner would use.

export function phone(digits: string) {
  const match = digits.match(/^1?(\d{3})(\d{3})(\d{4})$/);
  return match ? `(${match[1]}) ${match[2]}-${match[3]}` : digits;
}

export function clock(time: string, timeZone: string) {
  return new Date(time)
    .toLocaleTimeString("en-US", { hour: "numeric", minute: "2-digit", timeZone })
    .replace(":00", "");
}

const dayOf = (time: string, timeZone: string) =>
  new Date(time).toLocaleDateString("en-CA", { timeZone });

// "10:42 AM" for today, "31 Dec" for any other day.
export function when(time: string, timeZone: string) {
  const today = dayOf(new Date().toISOString(), timeZone);
  if (dayOf(time, timeZone) === today) return clock(time, timeZone);
  return new Date(time).toLocaleDateString("en-GB", { day: "numeric", month: "short", timeZone });
}

export function longDate(date: string) {
  return new Date(`${date}T12:00:00Z`).toLocaleDateString("en-GB", {
    weekday: "long",
    day: "numeric",
    month: "long",
    timeZone: "UTC",
  });
}

export function shiftDate(date: string, days: number) {
  const moved = new Date(`${date}T12:00:00Z`);
  moved.setUTCDate(moved.getUTCDate() + days);
  return moved.toISOString().slice(0, 10);
}

const text = (value: unknown) => (typeof value === "string" ? value : "");
export const sentence = (value: string) => value.charAt(0).toUpperCase() + value.slice(1);

// "book a cleaning for Ada Cole, Tuesday..." becomes "Booked a cleaning for Ada Cole, Tuesday..."
function done(details: string) {
  return details
    .replace(/, phone \d+$/, "")
    .replace(/^book /, "Booked ")
    .replace(/^move /, "Moved ")
    .replace(/^cancel /, "Cancelled ");
}

export function describeStep(step: Step): { title: string; detail: string; important: boolean } {
  const { name, input, result, succeeded } = step;
  const problem = sentence(text(result.error));

  switch (name) {
    case "list_services":
      return { title: "Looked up services and prices", detail: problem, important: false };
    case "get_opening_hours":
      return { title: "Looked up opening hours", detail: problem, important: false };
    case "search_documents":
      return {
        title: "Searched your documents",
        detail: problem || sentence(text(input.question)),
        important: false,
      };
    case "check_availability": {
      const date = text(input.date);
      const asked = /^\d{4}-\d{2}-\d{2}$/.test(date) ? longDate(date) : date;
      return {
        title: "Looked up free times",
        detail: problem || sentence(`${text(input.service)}, ${asked}`),
        important: false,
      };
    }
    case "find_appointments":
      return { title: "Looked up the caller's appointments", detail: problem, important: false };
    case "prepare_booking":
    case "prepare_move":
    case "prepare_cancel":
      return succeeded
        ? {
            title: "Checked the details with the caller",
            detail: sentence(text(result.read_back).replace(/, phone \d+$/, "")),
            important: false,
          }
        : { title: "Turned the request down", detail: problem, important: false };
    case "confirm":
      return succeeded
        ? { title: done(text(result.details)), detail: "The caller agreed first", important: true }
        : { title: "Held back", detail: problem, important: false };
    case "request_human":
      return succeeded
        ? {
            title: `Passed ${text(input.customer_name)} to ${text(result.job) || "your team"}`,
            detail: text(input.reason),
            important: true,
          }
        : { title: "Tried to pass the caller on", detail: problem, important: false };
    case "keep_in_touch":
      return succeeded
        ? {
            title: `Saved ${text(input.customer_name)} as a lead`,
            detail: sentence(text(input.interest)),
            important: true,
          }
        : { title: "Tried to save a lead", detail: problem, important: false };
    default:
      return { title: name, detail: problem, important: false };
  }
}

// ---- Placing visits on a timeline ----

// Hours since midnight in the clinic's time zone, so 2:30 PM is 14.5.
export function hoursInto(time: string, timeZone: string) {
  const [hours, minutes] = new Date(time)
    .toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit", timeZone })
    .split(":")
    .map(Number);
  return hours + minutes / 60;
}

export const plainHour = (time: string) => Number(time.slice(0, 2)) + Number(time.slice(3, 5)) / 60;
export const hourLabel = (hour: number) => `${hour % 12 || 12} ${hour % 24 < 12 ? "AM" : "PM"}`;

// "Wed 6 Jan 2027 at 10 AM"
export function visitTime(time: string, timeZone: string) {
  const day = new Date(time).toLocaleDateString("en-GB", {
    weekday: "short", day: "numeric", month: "short", year: "numeric", timeZone,
  });
  return `${day.replace(",", "")} at ${clock(time, timeZone)}`;
}

export const channelName = (channel: "chat" | "voice") => (channel === "voice" ? "Voice call" : "Website chat");

// Says where a document stands. A check that failed is never described as a clean one.
export function documentState({ status, ai_checked, flags }: Document) {
  if (status === "checking") return "Checking…";
  if (status === "approved") return "In use";
  if (!ai_checked) return "Not fully checked";
  if (flags === 0) return "No problems found";
  return flags === 1 ? "1 thing to look at" : `${flags} things to look at`;
}
