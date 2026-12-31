"use client";

import { useTransition } from "react";
import { logOut } from "@/app/team/actions";

export default function LogOut() {
  const [leaving, start] = useTransition();

  // A full page load, so no customer details stay in this tab's memory.
  const leave = () =>
    start(async () => {
      await logOut();
      window.location.replace("/team/login");
    });

  return (
    <button
      onClick={leave}
      disabled={leaving}
      className="text-sm text-white/80 underline underline-offset-4 hover:text-white"
    >
      Log out
    </button>
  );
}
