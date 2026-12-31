"use client";

import { FormEvent, useEffect, useRef, useState } from "react";

type Message = { from: "caller" | "receptionist"; text: string };

const WELCOME: Message = {
  from: "receptionist",
  text: "Hi, this is Bright Smile Dental. What can I help you with?",
};

const STARTERS = [
  "How much is a cleaning?",
  "I'd like to book a visit",
  "I need to move my appointment",
];

export default function Chat() {
  const [messages, setMessages] = useState<Message[]>([WELCOME]);
  const [conversationId, setConversationId] = useState<string | null>(null);
  const [draft, setDraft] = useState("");
  const [waiting, setWaiting] = useState(false);
  const [problem, setProblem] = useState("");
  const list = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLInputElement>(null);

  // Keep the newest message in view.
  useEffect(() => {
    list.current?.scrollTo({ top: list.current.scrollHeight });
  }, [messages, waiting, problem]);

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
      input.current?.focus();
    }
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    send(draft);
  }

  function startOver() {
    setMessages([WELCOME]);
    setConversationId(null);
    setDraft("");
    setProblem("");
    input.current?.focus();
  }

  return (
    <section
      aria-label="Chat with the front desk"
      className="flex h-[36rem] max-h-[85dvh] flex-col rounded-[2.5rem] bg-white p-5 sm:p-7"
    >
      <header className="flex items-start justify-between gap-4 pb-4">
        <div>
          <h2 className="text-xl font-semibold">Front desk</h2>
          <p className="text-sm">You&apos;re chatting with our AI receptionist.</p>
        </div>
        <button
          type="button"
          onClick={startOver}
          disabled={waiting}
          className="shrink-0 rounded-full px-3 py-1.5 text-sm font-medium underline underline-offset-4 disabled:opacity-40"
        >
          Start over
        </button>
      </header>

      <div ref={list} role="log" aria-live="polite" className="flex-1 space-y-3 overflow-y-auto py-2">
        {messages.map((message, index) => (
          <p
            key={index}
            className={
              message.from === "caller"
                ? "ml-auto w-fit max-w-[85%] rounded-3xl rounded-br-md bg-ink px-4 py-2.5 text-white [overflow-wrap:anywhere]"
                : "w-fit max-w-[85%] rounded-3xl rounded-bl-md bg-blush px-4 py-2.5 [overflow-wrap:anywhere]"
            }
          >
            <span className="sr-only">{message.from === "caller" ? "You: " : "Front desk: "}</span>
            {message.text}
          </p>
        ))}

        {waiting && (
          <p className="typing w-fit rounded-3xl rounded-bl-md bg-blush px-4 py-2.5 text-xl leading-none">
            <span className="sr-only">The front desk is typing</span>
            <span aria-hidden="true">•</span> <span aria-hidden="true">•</span>{" "}
            <span aria-hidden="true">•</span>
          </p>
        )}
      </div>

      {messages.length === 1 && !waiting && (
        <div className="flex flex-wrap gap-2 py-3">
          {STARTERS.map((starter) => (
            <button
              key={starter}
              type="button"
              onClick={() => send(starter)}
              className="rounded-full border-2 border-ink px-4 py-1.5 text-sm font-medium hover:bg-ink hover:text-white"
            >
              {starter}
            </button>
          ))}
        </div>
      )}

      {problem && (
        <p role="alert" className="py-2 text-sm font-medium text-berry">
          {problem}
        </p>
      )}

      <form onSubmit={submit} className="flex gap-2 pt-2">
        <label htmlFor="message" className="sr-only">
          Your message
        </label>
        <input
          id="message"
          ref={input}
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          maxLength={1000}
          autoComplete="off"
          placeholder="Type your message"
          className="min-w-0 flex-1 rounded-full bg-blush px-5 py-3 placeholder:text-ink/70"
        />
        <button
          type="submit"
          disabled={waiting || !draft.trim()}
          className="rounded-full bg-berry px-6 py-3 font-semibold text-white disabled:opacity-50"
        >
          Send
        </button>
      </form>
    </section>
  );
}