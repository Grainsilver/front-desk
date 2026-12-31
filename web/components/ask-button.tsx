"use client";

import { ReactNode } from "react";
import { useCall } from "@/components/call-provider";
import { useChat } from "@/components/chat-provider";

// Any part of the page can use this to ask the front desk a question.
export default function AskButton({
  question,
  className,
  children,
}: {
  question: string;
  className?: string;
  children: ReactNode;
}) {
  const { ask, waiting, setOpen } = useChat();
  const call = useCall();

  function choose() {
    // Don't cut off a call that is still going. Just bring it back into view.
    if (call.stage === "connecting" || call.stage === "live") return setOpen(true);
    call.leave();
    ask(question);
  }

  return (
    <button type="button" disabled={waiting} onClick={choose} className={className}>
      {children}
    </button>
  );
}
