import Link from "next/link";
import { Conversation, loadOffice } from "@/lib/office";
import { when } from "@/lib/words";

export default async function ConversationList({ current }: { current?: string }) {
  const data = await loadOffice<{ timezone: string; conversations: Conversation[] }>(
    "/office/conversations",
  );
  const conversations = data.conversations;

  if (conversations.length === 0) {
    return <p className="px-6">No conversations yet. They appear here as soon as someone writes.</p>;
  }

  return (
    <ul>
      {conversations.map((conversation) => (
        <li key={conversation.id} className="border-t border-ink/15">
          <Link
            href={`/team/conversations/${conversation.id}`}
            aria-current={conversation.id === current ? "true" : undefined}
            className="block px-6 py-3 hover:bg-blush aria-[current=true]:bg-blush"
          >
            <span className="flex justify-between gap-3">
              <strong className="truncate font-semibold">
                {conversation.customer ?? "Website visitor"}
                {conversation.channel === "voice" && <span className="font-normal"> (call)</span>}
              </strong>
              <span className="shrink-0 text-sm leading-6">
                {when(conversation.last_message_at, data.timezone)}
              </span>
            </span>
            <span className="flex items-center justify-between gap-3">
              <span className="truncate text-sm">{conversation.preview}</span>
              <span
                className={`shrink-0 rounded-full px-2.5 text-sm font-semibold ${
                  conversation.outcome === "Call back" ? "bg-berry text-white" : "bg-gum"
                }`}
              >
                {conversation.outcome}
              </span>
            </span>
          </Link>
        </li>
      ))}
    </ul>
  );
}
