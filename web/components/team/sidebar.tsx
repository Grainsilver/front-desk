import Link from "next/link";
import { ReactNode, Suspense } from "react";
import LogOut from "@/components/team/log-out";
import NavLink from "@/components/team/nav-link";

// These parts arrive a moment later, once the server says who is logged in.
type Props = { name: ReactNode; adminLinks: ReactNode; openRequests: ReactNode };

export default function Sidebar({ name, adminLinks, openRequests }: Props) {
  return (
    <div className="bg-ink text-white lg:sticky lg:top-0 lg:flex lg:h-dvh lg:flex-col lg:p-3.5">
      <div className="flex items-center justify-between px-5 pt-4 lg:block lg:px-3 lg:pb-7 lg:pt-3">
        <Link href="/team" className="text-xl font-bold tracking-tight">BSD</Link>
        <div className="flex gap-5 lg:hidden"><WebsiteLink /><LogOut /></div>
      </div>
      <nav aria-label="Team" className="flex flex-wrap gap-1 p-3 lg:flex-col lg:p-0">
        <Suspense>
          <NavLink href="/team" label="Today" />
          <NavLink href="/team/requests" label="Requests">{openRequests}</NavLink>
          <NavLink href="/team/calendar" label="Calendar" />
          <NavLink href="/team/customers" label="Customers" />
          <NavLink href="/team/leads" label="Leads" />
          <NavLink href="/team/conversations" label="Conversations" />
          {adminLinks}
        </Suspense>
      </nav>
      <div className="mt-auto hidden px-3 pb-2 lg:block">
        {name}
        <div className="flex gap-5"><WebsiteLink /><LogOut /></div>
      </div>
    </div>
  );
}

// Opens in a new tab, so nobody loses their place.
function WebsiteLink() {
  return (
    <a
      href="/" target="_blank" rel="noreferrer"
      className="text-sm text-white/80 underline underline-offset-4 hover:text-white"
    >
      View website
    </a>
  );
}
