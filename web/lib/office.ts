import "server-only";
import { cookies } from "next/headers";
import { redirect } from "next/navigation";

export const BACKEND_URL = process.env.BACKEND_URL ?? "http://127.0.0.1:8080";
export const SESSION_COOKIE = "staff_session";

export type Visit = {
  id: number;
  customer_id: number;
  customer: string;
  phone: string;
  service: string;
  starts_at: string;
  ends_at: string;
  booked_by: string | null;
};

// A customer who needs a person.
export type Handoff = {
  id: number;
  conversation_id: string;
  customer_name: string;
  phone: string;
  reason: string;
  created_at: string;
  job: string | null;
  assigned_to: number | null;
  assigned_name: string | null;
};

export type Requests = {
  timezone: string;
  sees_everything: boolean;
  requests: Handoff[];
  people: { id: number; full_name: string }[];
};

export type Job = { id: number; name: string; description: string };

export type Step = {
  id: number;
  conversation_id: string;
  name: string;
  input: Record<string, unknown>;
  result: Record<string, unknown>;
  succeeded: boolean;
  created_at: string;
};

export type Day = {
  date: string;
  today: string;
  now: string;
  timezone: string;
  opens: string | null;
  closes: string | null;
  visits: Visit[];
  sees_everything: boolean;
  handoffs: Handoff[];
  activity: Step[];
};

export type Channel = "chat" | "voice";

export type Conversation = {
  id: string;
  channel: Channel;
  started_at: string;
  last_message_at: string;
  preview: string;
  customer: string | null;
  outcome: string;
};

export type ConversationView = {
  timezone: string;
  conversation: Conversation;
  messages: { id: number; speaker: "caller" | "receptionist"; body: string; created_at: string }[];
  steps: Step[];
};

export type Week = {
  today: string;
  now: string;
  timezone: string;
  days: { date: string; opens: string | null; closes: string | null; visits: Visit[] }[];
};

export type Customer = {
  id: number;
  full_name: string;
  phone: string;
  visits: number;
  last_visit: string | null;
  next_visit: string | null;
};

export type CustomerView = {
  timezone: string;
  customer: Customer;
  visits: {
    id: number;
    service: string;
    price_usd: number;
    starts_at: string;
    status: "booked" | "cancelled";
    is_upcoming: boolean;
    booked_by: string | null;
  }[];
  chats: { id: string; started_at: string; channel: Channel }[];
};

export type ServiceSettings = {
  id: number;
  name: string;
  price_usd: number;
  duration_minutes: number;
  active: boolean;
};

export type Settings = {
  services: ServiceSettings[];
  hours: { weekday: number; opens: string; closes: string }[];
  facts: string;
};

export type Role = "admin" | "staff";
export type Me = { id: number; full_name: string; email: string; role: Role };
export type TeamMember = Me & {
  active: boolean;
  away: boolean;
  job_ids: number[];
  open_requests: number;
};

export type LeadStatus = "new" | "contacted" | "booked" | "lost";
export type Lead = {
  id: number;
  conversation_id: string;
  full_name: string;
  phone: string;
  interest: string;
  status: LeadStatus;
  notes: string;
  created_at: string;
};

export type Document = {
  id: number;
  title: string;
  status: "checking" | "ready" | "approved";
  ai_checked: boolean;
  page_count: number;
  flags: number;
  serious_flags: number;
  approved_by: string | null;
  created_at: string;
  approved_at: string | null;
};

export type Flag = {
  severity: "high" | "medium" | "low";
  category: string;
  page: number;
  quote: string;
  problem: string;
  suggestion: string;
  found_by_ai: boolean;
};

export type DocumentView = {
  timezone: string;
  document: Document;
  pages: string[];
  flags: Flag[];
};

export type Overview = {
  days: number;
  chats: number;
  chats_while_closed: number;
  visits_by_receptionist: number;
  waiting_for_call: number;
  by_day: { date: string; chats: number; visits: number }[];
  services: { name: string; visits: number; value_usd: number }[];
  leads: { status: LeadStatus; people: number }[];
};

// Asks the Rust server for something, as the person who is logged in.
export async function callOffice(
  path: string,
  method: "GET" | "POST" | "DELETE" = "GET",
  body?: unknown,
) {
  const token = (await cookies()).get(SESSION_COOKIE)?.value;
  if (!token) redirect("/team/login");

  // A file goes as it is. Everything else goes as JSON.
  const isFile = body instanceof FormData;
  const response = await fetch(`${BACKEND_URL}${path}`, {
    method,
    cache: "no-store",
    headers: {
      Authorization: `Bearer ${token}`,
      ...(!isFile && { "Content-Type": "application/json" }),
    },
    body: isFile ? body : body === undefined ? undefined : JSON.stringify(body),
    // Reading or learning a long document takes a while.
    signal: AbortSignal.timeout(path.startsWith("/admin/documents") ? 90_000 : 15_000),
  });

  if (response.status === 401) redirect("/team/login");
  if (response.status === 403) redirect("/team");
  return response;
}

export async function loadOffice<T>(path: string): Promise<T> {
  const found = await findOffice<T>(path);
  // Every server that matches this website has this page's data.
  if (found === null) throw new Error(`The server has no ${path}. It may be an older version.`);
  return found;
}

// For one customer or one conversation, which may not exist.
export async function findOffice<T>(path: string): Promise<T | null> {
  const response = await callOffice(path);
  if (response.status === 404) return null;
  if (!response.ok) throw new Error(`The server answered ${response.status} for ${path}`);
  return response.json();
}
