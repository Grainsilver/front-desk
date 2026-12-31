import { Suspense } from "react";
import Loading from "@/components/team/loading";
import RequestCard from "@/components/team/request-card";
import { loadOffice, Requests } from "@/lib/office";

export default function RequestsPage() {
  return (
    <Suspense fallback={<Loading />}>
      <RequestList />
    </Suspense>
  );
}

async function RequestList() {
  const { requests, people, sees_everything, timezone } = await loadOffice<Requests>("/office/requests");

  return (
    <main className="max-w-3xl p-5 sm:p-8">
      <h1 className="text-4xl font-bold leading-none tracking-tight">
        {sees_everything ? "Requests" : "Your requests"}
      </h1>
      <p className="mt-2.5 max-w-prose">
        {sees_everything
          ? "Customers who need a person. Your receptionist gives each one to someone who does that job."
          : "Customers your receptionist passed to you, longest wait first."}
      </p>
      {requests.length === 0 ? (
        <p className="mt-8 text-lg">Nobody is waiting.</p>
      ) : (
        <ul className="mt-8 divide-y divide-gum rounded-[1.75rem] bg-blush p-5 sm:p-7">
          {requests.map((request) => (
            <RequestCard
              key={request.id} request={request} timeZone={timezone}
              showsWho={sees_everything} people={people}
            />
          ))}
        </ul>
      )}
    </main>
  );
}
