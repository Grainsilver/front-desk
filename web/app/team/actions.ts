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
  redirect("/team");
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
  redirect("/team/login");
}

export async function markAsCalled(form: FormData) {
  const id = Number(form.get("id"));
  if (Number.isInteger(id)) await callOffice(`/office/handoffs/${id}/close`, "POST");
  revalidatePath("/team", "layout");
}
