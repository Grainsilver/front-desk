"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { ReactNode } from "react";
import { logOut } from "@/app/team/actions";

const PAGES = [
  { href: "/team", label: "Today" },
  { href: "/team/conversations", label: "Conversations" },
  { href: "/team/call-backs", label: "Call-backs" },
];

export default function Sidebar({ name }: { name: ReactNode }) {
  const path = usePathname();
  const isCurrent = (href: string) => (href === "/team" ? path === href : path.startsWith(href));

  return (
    <div className="bg-ink text-white lg:sticky lg:top-0 lg:flex lg:h-dvh lg:flex-col lg:p-3.5">
      <div className="flex items-center justify-between px-5 pt-4 lg:block lg:px-3 lg:pb-7 lg:pt-3">
        <Link href="/team" className="text-xl font-bold tracking-tight">BSD</Link>
        <form action={logOut} className="lg:hidden">
          <button className="text-sm underline underline-offset-4">Log out</button>
        </form>
      </div>
      <nav aria-label="Team" className="flex gap-1 overflow-x-auto p-3 lg:flex-col lg:p-0">
        {PAGES.map(({ href, label }) => (
          <Link
            key={href}
            href={href}
            aria-current={isCurrent(href) ? "page" : undefined}
            className="whitespace-nowrap rounded-xl px-3 py-2 text-white/80 hover:text-white aria-[current=page]:bg-gum aria-[current=page]:font-semibold aria-[current=page]:text-ink"
          >
            {label}
          </Link>
        ))}
      </nav>
      <div className="mt-auto hidden px-3 pb-2 lg:block">
        <p className="font-semibold">{name}</p>
        <form action={logOut}>
          <button className="text-sm text-white/80 underline underline-offset-4 hover:text-white">
            Log out
          </button>
        </form>
      </div>
    </div>
  );
}
