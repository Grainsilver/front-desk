import type { Metadata } from "next";
import { unstable_rethrow } from "next/navigation";
import { ReactNode, Suspense } from "react";
import Refresh from "@/components/team/refresh";
import Sidebar from "@/components/team/sidebar";
import { loadOffice } from "@/lib/office";

export const metadata: Metadata = { title: "BSD team" };

async function StaffName() {
  const staff = await loadOffice<{ full_name: string }>("/staff/me").catch((error) => {
    // Let "please log in" through. If the server is off, the page itself says so.
    unstable_rethrow(error);
    return null;
  });
  return <>{staff?.full_name}</>;
}

export default function OfficeLayout({ children }: { children: ReactNode }) {
  return (
    <div className="min-h-dvh bg-white lg:grid lg:grid-cols-[14.5rem_1fr]">
      <Suspense>
        <Sidebar name={<Suspense fallback="…"><StaffName /></Suspense>} />
      </Suspense>
      <div className="min-w-0">{children}</div>
      <Refresh />
    </div>
  );
}
