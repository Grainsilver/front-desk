"use client";

import { useActionState } from "react";
import { logIn } from "@/app/team/actions";

const field = "mt-1.5 w-full rounded-2xl bg-blush px-5 py-3.5 text-lg";

export default function LoginForm() {
  const [state, action, waiting] = useActionState(logIn, { problem: "", email: "" });

  return (
    <form action={action} className="w-full max-w-sm">
      <h1 className="text-3xl font-bold tracking-tight">Staff login</h1>

      <label htmlFor="email" className="mt-8 block font-semibold">Email</label>
      <input
        id="email" name="email" type="email" required autoComplete="username"
        defaultValue={state.email} className={field}
      />

      <label htmlFor="password" className="mt-5 block font-semibold">Password</label>
      <input
        id="password" name="password" type="password" required autoComplete="current-password"
        className={field}
      />

      {state.problem && (
        <p role="alert" className="mt-5 font-medium text-berry">{state.problem}</p>
      )}

      <button
        disabled={waiting}
        className="mt-7 w-full rounded-full bg-berry py-3.5 text-lg font-semibold text-white disabled:opacity-60"
      >
        {waiting ? "Logging in…" : "Log in"}
      </button>
    </form>
  );
}
