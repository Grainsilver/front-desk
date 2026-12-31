"use server";

import { cookies } from "next/headers";
import { redirect } from "next/navigation";
import { revalidatePath } from "next/cache";
import { BACKEND_URL, callOffice, SESSION_COOKIE } from "@/lib/office";

export type LoginState = { problem: string; email: string };

export async function logIn(_: LoginState, form: FormData): Promise<LoginState> {
  const email = String(form.get("email") ?? "");
  const password = String(form.get("password") ?? "");
  let token = "";
  let home = "/team";

  try {
    const response = await fetch(`${BACKEND_URL}/staff/login`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ email, password }),
      signal: AbortSignal.timeout(15_000),
    });
    const answer = await response.json();
    if (!response.ok) {
      const problem = String(answer.error);
      return { problem: `${problem.charAt(0).toUpperCase()}${problem.slice(1)}.`, email };
    }
    token = answer.token;
    if (answer.role === "admin") home = "/team/overview";
  } catch {
    return { problem: "The clinic's server isn't answering. Start it, then try again.", email };
  }

  // The browser keeps the login, but scripts on the page can't read it.
  (await cookies()).set(SESSION_COOKIE, token, {
    httpOnly: true,
    sameSite: "lax",
    secure: process.env.NODE_ENV === "production",
    path: "/",
    maxAge: 60 * 60 * 12,
  });
  redirect(home);
}

export async function logOut() {
  const jar = await cookies();
  const token = jar.get(SESSION_COOKIE)?.value;
  jar.delete(SESSION_COOKIE);

  // Even if the server is off, this browser is logged out.
  await fetch(`${BACKEND_URL}/staff/logout`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}` },
    signal: AbortSignal.timeout(5_000),
  }).catch(() => null);
}

export async function markAsCalled(form: FormData) {
  const id = Number(form.get("id"));
  if (Number.isInteger(id)) await callOffice(`/office/handoffs/${id}/close`, "POST");
  revalidatePath("/team", "layout");
}

// ---- Forms that can go wrong: they say what happened, next to the button ----

export type Saved = { problem?: string; done?: string };

async function send(path: string, body: unknown, done: string): Promise<Saved> {
  const response = await callOffice(path, "POST", body);
  if (!response.ok) {
    const problem = String((await response.json().catch(() => ({}))).error ?? "that didn't save");
    return { problem: `${problem.charAt(0).toUpperCase()}${problem.slice(1)}.` };
  }
  revalidatePath("/team", "layout");
  return { done };
}

const read = (form: FormData, field: string) => String(form.get(field) ?? "");

export async function saveLead(_: Saved, form: FormData) {
  const body = { status: read(form, "status"), notes: read(form, "notes") };
  return send(`/office/leads/${Number(form.get("id"))}`, body, "Saved");
}

export async function addPerson(_: Saved, form: FormData) {
  const body = {
    full_name: read(form, "full_name"),
    email: read(form, "email"),
    role: read(form, "role"),
    password: read(form, "password"),
  };
  return send("/admin/staff", body, `${body.full_name.trim()} can log in now`);
}

export async function changeAccess(_: Saved, form: FormData) {
  const body = { role: read(form, "role"), active: read(form, "active") === "true" };
  return send(`/admin/staff/${Number(form.get("id"))}`, body, "Saved");
}

export async function resetPassword(_: Saved, form: FormData) {
  const body = { password: read(form, "password") };
  return send(`/admin/staff/${Number(form.get("id"))}/password`, body, "Password changed");
}

export async function bookVisit(_: Saved, form: FormData): Promise<Saved> {
  const phone = read(form, "phone");
  const saved = await send(
    "/appointments",
    {
      service: read(form, "service"),
      customer_name: read(form, "customer_name"),
      phone,
      starts_at: read(form, "starts_at"),
    },
    "Booked",
  );
  if (saved.problem) return saved;
  redirect(`/team?date=${read(form, "date")}`);
}

export async function cancelVisit(_: Saved, form: FormData) {
  const path = `/appointments/${Number(form.get("id"))}/cancel`;
  return send(path, { phone: read(form, "phone") }, "Cancelled");
}
