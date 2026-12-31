import Link from "next/link";
import { notFound } from "next/navigation";
import { Suspense } from "react";
import ConversationList from "@/components/team/conversation-list";
import Loading from "@/components/team/loading";
import { ConversationView, findOffice } from "@/lib/office";
import { channelName, describeStep, when } from "@/lib/words";

type Params = Pick<PageProps<"/team/conversations/[id]">, "params">;

export default function ConversationPage({ params }: Params) {
  return (
    <Suspense fallback={<Loading />}>
      <ConversationDetail params={params} />
    </Suspense>
  );
}

async function ConversationDetail({ params }: Params) {
  const { id } = await params;
  const view = await findOffice<ConversationView>(`/office/conversations/${encodeURIComponent(id)}`);
  if (!view) notFound();

  const { conversation, messages, steps, timezone } = view;

  return (
    <main className="lg:grid lg:h-dvh lg:grid-cols-[21rem_1fr] xl:grid-cols-[21rem_1fr_21rem]">
      <section className="hidden overflow-y-auto border-r border-ink/15 pb-8 lg:block">
        <h2 className="px-6 pb-5 pt-8 text-3xl font-bold leading-none tracking-tight">Conversations</h2>
        <ConversationList current={conversation.id} />
      </section>

      <div className="contents lg:block lg:overflow-y-auto xl:contents">
        <section aria-labelledby="chat-title" className="p-5 sm:p-8 xl:overflow-y-auto">
          <Link href="/team/conversations" className="underline underline-offset-4 lg:hidden">
            All conversations
          </Link>
          <h1 id="chat-title" className="mt-4 text-3xl font-bold leading-none tracking-tight lg:mt-0">
            {conversation.customer ?? "Website visitor"}
          </h1>
          <p className="mt-2">{channelName(conversation.channel)}, {when(conversation.started_at, timezone)}</p>

          <ol className="mt-7 space-y-3">
            {messages.map((message) => (
              <li
                key={message.id}
                className={
                  message.speaker === "caller"
                    ? "ml-auto w-fit max-w-[85%] rounded-3xl rounded-br-md bg-ink px-4 py-2.5 text-white [overflow-wrap:anywhere]"
                    : "w-fit max-w-[85%] rounded-3xl rounded-bl-md bg-blush px-4 py-2.5 [overflow-wrap:anywhere]"
                }
              >
                <span className="sr-only">
                  {message.speaker === "caller" ? "Customer: " : "Receptionist: "}
                </span>
                {message.body}
              </li>
            ))}
          </ol>
        </section>

        <section
          aria-labelledby="steps-title"
          className="border-ink/15 p-5 sm:p-8 xl:overflow-y-auto xl:border-l xl:px-7"
        >
          <h2 id="steps-title" className="mb-5 text-xl font-semibold">What your receptionist did</h2>
          {steps.length === 0 ? (
            <p>It answered without looking anything up or changing anything.</p>
          ) : (
            <ol className="ml-1.5 border-l-[3px] border-gum">
              {steps.map((step) => {
                const { title, detail, important } = describeStep(step);
                return (
                  <li key={step.id} className="relative pb-5 pl-5 last:pb-0">
                    <span
                      aria-hidden="true"
                      className={`absolute -left-[9px] top-1 size-[15px] rounded-full ${
                        important ? "bg-berry" : step.succeeded ? "bg-gum" : "border-[3px] border-berry bg-white"
                      }`}
                    />
                    <p className="font-semibold leading-snug">{title}</p>
                    {detail && <p className="text-sm [overflow-wrap:anywhere]">{detail}</p>}
                  </li>
                );
              })}
            </ol>
          )}
        </section>
      </div>
    </main>
  );
}
