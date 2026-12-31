"use client";

import { createContext, ReactNode, useContext, useState } from "react";

export type Message = { from: "caller" | "receptionist"; text: string };

const WELCOME: Message = {
  from: "receptionist",
  text: "Hi, this is Bright Smile Dental. What can I help you with?",
};

type ChatState = {
  messages: Message[];
  draft: string;
  setDraft: (text: string) => void;
  waiting: boolean;
  problem: string;
  send: (text: string) => Promise<void>;
  startOver: () => void;
  open: boolean;
  setOpen: (open: boolean) => void;
  ask: (text: string) => void;
};

const ChatContext = createContext<ChatState | null>(null);

export function useChat() {
  const chat = useContext(ChatContext);
  if (!chat) throw new Error("useChat must be used inside ChatProvider");
  return chat;
}

// One conversation, shared by the chat in the page and the one that floats over it.
export function ChatProvider({ children }: { children: ReactNode }) {
  const [messages, setMessages] = useState<Message[]>([WELCOME]);
  const [conversationId, setConversationId] = useState<string | null>(null);
  const [draft, setDraft] = useState("");
  const [waiting, setWaiting] = useState(false);
  const [problem, setProblem] = useState("");
  const [open, setOpen] = useState(false);

  async function send(text: string) {
    const message = text.trim();
    if (!message || waiting) return;

    setProblem("");
    setDraft("");
    setWaiting(true);
    setMessages((current) => [...current, { from: "caller", text: message }]);

    try {
      const response = await fetch("/api/chat", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ conversation_id: conversationId, message }),
      });
      const answer = await response.json();
      if (!response.ok) throw new Error(answer.error);

      setConversationId(answer.conversation_id);
      setMessages((current) => [...current, { from: "receptionist", text: answer.reply }]);
    } catch (error) {
      // Take the message back out and return it to the box, ready to send again.
      setMessages((current) => current.slice(0, -1));
      setDraft(message);
      setProblem(
        error instanceof Error && error.message
          ? error.message
          : "Your message didn't send. Please try again.",
      );
    } finally {
      setWaiting(false);
    }
  }

  function startOver() {
    setMessages([WELCOME]);
    setConversationId(null);
    setDraft("");
    setProblem("");
  }

  function ask(text: string) {
    setOpen(true);
    send(text);
  }

  return (
    <ChatContext
      value={{
        messages, draft, setDraft, waiting, problem, send, startOver, open, setOpen, ask,
      }}
    >
      {children}
    </ChatContext>
  );
}
