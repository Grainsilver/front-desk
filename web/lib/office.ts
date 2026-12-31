import "server-only";
import { cookies } from "next/headers";
import { redirect } from "next/navigation";

export const BACKEND_URL = process.env.BACKEND_URL ?? "http://127.0.0.1:8080";
export const SESSION_COOKIE = "staff_session";

export type Visit = {
  id: number;
  customer: string;
  phone: string;
  service: string;
  starts_at: string;
  ends_at: string;
};

export type Handoff = {
  id: number;
  conversation_id: string;
  customer_name: string;
  phone: string;
  reason: string;
  created_at: string;
};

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
  handoffs: Handoff[];
  activity: Step[];
};

export type Conversation = {
  id: string;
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

// Asks the Rust server for something, as the person who is logged in.
export async function callOffice(path: string, method: "GET" | "POST" = "GET") {
  const token = (await cookies()).get(SESSION_COOKIE)?.value;
  if (!token) redirect("/team/login");

  const response = await fetch(`${BACKEND_URL}${path}`, {
    method,
    cache: "no-store",
    headers: { Authorization: `Bearer ${token}` },
    signal: AbortSignal.timeout(15_000),
  });

  if (response.status === 401) redirect("/team/login");
  return response;
}

export async function loadOffice<T>(path: string): Promise<T | null> {
  const response = await callOffice(path);
  if (response.status === 404) return null;
  if (!response.ok) throw new Error(`The server answered ${response.status} for ${path}`);
  return response.json();
}
