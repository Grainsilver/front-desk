"use client";

import { ReactNode } from "react";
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
  const { ask, waiting } = useChat();

  return (
    <button type="button" disabled={waiting} onClick={() => ask(question)} className={className}>
      {children}
    </button>
  );
}
