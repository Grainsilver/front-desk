import type { Metadata } from "next";
import { unstable_rethrow } from "next/navigation";
import { cache, ReactNode, Suspense } from "react";
import NavLink from "@/components/team/nav-link";
import Refresh from "@/components/team/refresh";
import Sidebar from "@/components/team/sidebar";
import { loadOffice, Me, Requests } from "@/lib/office";

export const metadata: Metadata = { title: "BSD team" };

// Asked twice on each page, but only fetched once.
const whoAmI = cache(() =>
  loadOffice<Me>("/staff/me").catch((error) => {
    // Let "please log in" through. If the server is off, the page itself says so.
    unstable_rethrow(error);
    return null;
  }),
);

async function Name() {
  const me = await whoAmI();
  if (!me) return null;
  return (
    <>
      <p className="font-semibold">{me.full_name}</p>
      <p className="text-sm text-white/80">{me.role === "admin" ? "Admin" : "Staff"}</p>
    </>
  );
}

// This only hides the links. The Rust server is what refuses everyone else.
async function AdminLinks() {
  const me = await whoAmI();
  if (me?.role !== "admin") return null;
  return (
    <>
      <span aria-hidden="true" className="hidden bg-white/25 lg:mx-3 lg:my-3 lg:block lg:h-px" />
      <NavLink href="/team/overview" label="Overview" />
      <NavLink href="/team/documents" label="Documents" />
      <NavLink href="/team/people" label="People" />
      <NavLink href="/team/settings" label="Settings" />
    </>
  );
}

// How many requests are open: all of them for an admin, your own for everyone else.
async function OpenRequests() {
  const list = await loadOffice<Requests>("/office/requests").catch((error) => {
    unstable_rethrow(error);
    return null;
  });
  if (!list || list.requests.length === 0) return null;
  return (
    <span className="ml-2 rounded-full bg-white px-2 text-sm font-semibold leading-6 text-ink">
      {list.requests.length}
      <span className="sr-only"> open</span>
    </span>
  );
}

export default function OfficeLayout({ children }: { children: ReactNode }) {
  return (
    <div className="min-h-dvh bg-white lg:grid lg:grid-cols-[14.5rem_1fr]">
      <Sidebar
        name={<Suspense><Name /></Suspense>}
        openRequests={<Suspense><OpenRequests /></Suspense>}
        adminLinks={<Suspense><AdminLinks /></Suspense>}
      />
      <div className="min-w-0">{children}</div>
      <Refresh />
    </div>
  );
}
