import { Suspense } from "react";
import ConversationList from "@/components/team/conversation-list";
import Loading from "@/components/team/loading";

export default function Conversations() {
  return (
    <main className="lg:grid lg:min-h-dvh lg:grid-cols-[21rem_1fr]">
      <section className="border-ink/15 pb-8 lg:border-r">
        <h1 className="px-6 pb-5 pt-8 text-3xl font-bold leading-none tracking-tight">Conversations</h1>
        <Suspense fallback={<Loading />}>
          <ConversationList />
        </Suspense>
      </section>
      <p className="hidden p-10 text-lg lg:block">
        Pick a conversation to read it and see every step your receptionist took.
      </p>
    </main>
  );
}
