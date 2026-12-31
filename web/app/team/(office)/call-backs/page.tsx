import { Suspense } from "react";
import CallBack from "@/components/team/call-back";
import Loading from "@/components/team/loading";
import { Day, loadOffice } from "@/lib/office";

export default function CallBacks() {
  return (
    <Suspense fallback={<Loading />}>
      <CallBackList />
    </Suspense>
  );
}

async function CallBackList() {
  const day = await loadOffice<Day>("/office/day");
  if (!day) return null;

  return (
    <main className="max-w-3xl p-5 sm:p-8">
      <h1 className="text-4xl font-bold leading-none tracking-tight">Call-backs</h1>
      <p className="mt-2.5">People who asked your receptionist for a person, longest wait first.</p>
      {day.handoffs.length === 0 ? (
        <p className="mt-8 text-lg">Nobody is waiting for a call.</p>
      ) : (
        <ul className="mt-8 divide-y divide-gum rounded-[1.75rem] bg-blush p-5 sm:p-7">
          {day.handoffs.map((person) => (
            <CallBack key={person.id} person={person} timeZone={day.timezone} />
          ))}
        </ul>
      )}
    </main>
  );
}
