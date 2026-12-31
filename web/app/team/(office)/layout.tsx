import type { Metadata } from "next";
import { unstable_rethrow } from "next/navigation";
import { cache, ReactNode, Suspense } from "react";
import NavLink from "@/components/team/nav-link";
import Refresh from "@/components/team/refresh";
import Sidebar from "@/components/team/sidebar";
import { loadOffice, Me } from "@/lib/office";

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
      <p className="text-sm text-white/80">{me.role === "admin" ? "Admin" : "Front desk"}</p>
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

export default function OfficeLayout({ children }: { children: ReactNode }) {
  return (
    <div className="min-h-dvh bg-white lg:grid lg:grid-cols-[14.5rem_1fr]">
      <Sidebar
        name={<Suspense><Name /></Suspense>}
        adminLinks={<Suspense><AdminLinks /></Suspense>}
      />
      <div className="min-w-0">{children}</div>
      <Refresh />
    </div>
  );
}
