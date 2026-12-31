import Link from "next/link";
import { markAsCalled } from "@/app/team/actions";
import type { Handoff } from "@/lib/office";
import { phone, when } from "@/lib/words";

export default function CallBack({ person, timeZone }: { person: Handoff; timeZone: string }) {
  return (
    <li className="py-4 first:pt-0 last:pb-0">
      <p>
        <strong className="font-semibold">{person.customer_name}</strong>{" "}
        <span className="text-sm">asked at {when(person.created_at, timeZone)}</span>
      </p>
      <p className="[overflow-wrap:anywhere]">{person.reason}</p>
      <div className="mt-2.5 flex flex-wrap items-center gap-x-4 gap-y-2">
        <form action={markAsCalled}>
          <input type="hidden" name="id" value={person.id} />
          <button className="rounded-full bg-berry px-4 py-1.5 font-semibold text-white">
            Mark as called
          </button>
        </form>
        <a href={`tel:${person.phone}`} className="underline underline-offset-4">
          {phone(person.phone)}
        </a>
        <Link href={`/team/conversations/${person.conversation_id}`} className="underline underline-offset-4">
          Read the chat
        </Link>
      </div>
    </li>
  );
}
