"use server";

import { cookies } from "next/headers";
import { redirect } from "next/navigation";
import { revalidatePath } from "next/cache";
import { after } from "next/server";
import { BACKEND_URL } from "@/lib/backend";
import { callOffice, SESSION_COOKIE } from "@/lib/office";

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

// ---- Forms that can go wrong: they say what happened, next to the button ----

export type Saved = { problem?: string; done?: string };

async function send(
  path: string,
  body: unknown,
  done: string,
  method: "POST" | "DELETE" = "POST",
): Promise<Saved> {
  const response = await callOffice(path, method, body);
  if (!response.ok) {
    const problem = String((await response.json().catch(() => ({}))).error ?? "that didn't save");
    return { problem: `${problem.charAt(0).toUpperCase()}${problem.slice(1)}.` };
  }
  revalidatePath("/team", "layout");
  return { done };
}

const read = (form: FormData, field: string) => String(form.get(field) ?? "");

const jobIds = (form: FormData) => form.getAll("job_ids").map(Number);

export async function closeRequest(_: Saved, form: FormData) {
  return send(`/office/requests/${Number(form.get("id"))}/close`, undefined, "Done");
}

export async function assignRequest(_: Saved, form: FormData) {
  const body = { staff_id: Number(form.get("staff_id")) };
  return send(`/admin/requests/${Number(form.get("id"))}/assign`, body, "Saved");
}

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
    job_ids: jobIds(form),
  };
  return send("/admin/staff", body, `${body.full_name.trim()} can log in now`);
}

export async function changeAccess(_: Saved, form: FormData) {
  const body = { role: read(form, "role"), active: read(form, "active") === "true" };
  return send(`/admin/staff/${Number(form.get("id"))}`, body, "Saved");
}

export async function changeWork(_: Saved, form: FormData) {
  const body = { job_ids: jobIds(form), away: read(form, "away") === "true" };
  return send(`/admin/staff/${Number(form.get("id"))}/work`, body, "Saved");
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

// ---- Settings ----

const serviceDetails = (form: FormData) => ({
  name: read(form, "name"),
  price_usd: Number(form.get("price_usd")),
  duration_minutes: Number(form.get("duration_minutes")),
});

export async function addService(_: Saved, form: FormData) {
  return send("/admin/services", serviceDetails(form), "Added. Your receptionist offers it now");
}

export async function changeService(_: Saved, form: FormData) {
  const body = { ...serviceDetails(form), active: read(form, "active") === "true" };
  return send(`/admin/services/${Number(form.get("id"))}`, body, "Saved");
}

export async function saveHours(_: Saved, form: FormData): Promise<Saved> {
  const days = [1, 2, 3, 4, 5, 6, 7]
    .filter((day) => form.get(`open-${day}`) === "on")
    .map((day) => ({
      weekday: day,
      opens: `${read(form, `opens-${day}`).slice(0, 5)}:00`,
      closes: `${read(form, `closes-${day}`).slice(0, 5)}:00`,
    }));

  const response = await callOffice("/admin/hours", "POST", { days });
  const answer = await response.json().catch(() => ({}));
  if (!response.ok) {
    const problem = String(answer.error ?? "that didn't save");
    return { problem: `${problem.charAt(0).toUpperCase()}${problem.slice(1)}.` };
  }

  revalidatePath("/team", "layout");
  const outside = Number(answer.visits_outside);
  if (outside === 0) return { done: "Saved" };
  return {
    done:
      outside === 1
        ? "Saved. 1 visit is already booked outside these hours. It is still in your calendar."
        : `Saved. ${outside} visits are already booked outside these hours. They are still in your calendar.`,
  };
}

export async function saveFacts(_: Saved, form: FormData) {
  return send("/admin/facts", { facts: read(form, "facts") }, "Saved. Your receptionist knows this now");
}

// ---- Jobs ----

const jobDetails = (form: FormData) => ({
  name: read(form, "name"),
  description: read(form, "description"),
});

export async function addJob(_: Saved, form: FormData) {
  return send("/admin/jobs", jobDetails(form), "Added. Now choose who does it");
}

export async function changeJob(_: Saved, form: FormData) {
  return send(`/admin/jobs/${Number(form.get("id"))}`, jobDetails(form), "Saved");
}

export async function deleteJob(_: Saved, form: FormData) {
  return send(`/admin/jobs/${Number(form.get("id"))}`, undefined, "Deleted", "DELETE");
}

// ---- Documents ----

// The check takes a minute or two, so it runs after this page has already answered.
function runCheck(id: number) {
  after(async () => {
    await callOffice(`/admin/documents/${id}/run-check`, "POST", undefined, 280_000).catch((error) =>
      console.error("A document check stopped:", error),
    );
  });
}

export async function uploadDocument(_: Saved, form: FormData): Promise<Saved> {
  const body = new FormData();
  body.set("title", read(form, "title"));
  body.set("file", form.get("file") ?? "");

  const response = await callOffice("/admin/documents", "POST", body);
  const answer = await response.json().catch(() => ({}));
  if (!response.ok) {
    const problem = String(answer.error ?? "that didn't upload");
    return { problem: `${problem.charAt(0).toUpperCase()}${problem.slice(1)}.` };
  }
  runCheck(Number(answer.id));
  revalidatePath("/team", "layout");
  return { done: "Uploaded. We're checking it now" };
}

export async function checkDocument(_: Saved, form: FormData) {
  const id = Number(form.get("id"));
  const saved = await send(`/admin/documents/${id}/check`, undefined, "Checking again");
  if (!saved.problem) runCheck(id);
  return saved;
}

export async function approveDocument(_: Saved, form: FormData) {
  return send(`/admin/documents/${Number(form.get("id"))}/approve`, undefined, "Approved");
}

export async function deleteDocument(_: Saved, form: FormData): Promise<Saved> {
  const path = `/admin/documents/${Number(form.get("id"))}`;
  const saved = await send(path, undefined, "Deleted", "DELETE");
  if (saved.problem) return saved;
  redirect("/team/documents");
}
