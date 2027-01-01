import type { Metadata } from "next";
import { cookies } from "next/headers";
import Link from "next/link";
import { redirect } from "next/navigation";
import { Suspense } from "react";
import LoginForm from "@/components/team/login-form";
import { BACKEND_URL } from "@/lib/backend";
import { Me, SESSION_COOKIE } from "@/lib/office";

export const metadata: Metadata = { title: "Log in to BSD" };

// Someone who is still logged in goes straight to their screen.
async function SkipIfLoggedIn() {
  const token = (await cookies()).get(SESSION_COOKIE)?.value;
  if (!token) return null;

  const me: Me | null = await fetch(`${BACKEND_URL}/staff/me`, {
    cache: "no-store",
    headers: { Authorization: `Bearer ${token}` },
    signal: AbortSignal.timeout(5_000),
  })
    .then((response) => (response.ok ? response.json() : null))
    .catch(() => null);
  if (me) redirect(me.role === "admin" ? "/team/overview" : "/team");
  return null;
}

export default function LoginPage() {
  return (
    <main className="grid min-h-dvh lg:grid-cols-[1.1fr_1fr]">
      <Suspense><SkipIfLoggedIn /></Suspense>
      <div className="flex flex-col justify-between gap-10 bg-gum p-7 sm:p-12">
        <div className="flex items-center justify-between gap-6">
          <p className="text-xl font-bold tracking-tight">BSD</p>
          <Link href="/" className="font-medium underline underline-offset-4">Back to the website</Link>
        </div>
        <p className="max-w-[14ch] text-5xl font-bold leading-[0.96] tracking-tight sm:text-7xl">
          See what your front desk did today
        </p>
        <div aria-hidden="true" className="hidden gap-1.5 sm:flex">
          {[9, 12, 15, 15, 12, 9].map((height, index) => (
            <span
              key={index}
              className="flex-1 rounded-[50%_50%_44%_44%/1.6rem_1.6rem_2.4rem_2.4rem] bg-white"
              style={{ height: `${height}rem` }}
            />
          ))}
        </div>
      </div>
      <div className="flex items-center p-7 sm:p-12">
        <LoginForm />
      </div>
    </main>
  );
}
