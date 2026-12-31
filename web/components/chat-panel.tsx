"use client";

import { FormEvent, ReactNode, useEffect, useId, useRef } from "react";
import { useCall } from "@/components/call-provider";
import CallView from "@/components/call-view";
import { useChat } from "@/components/chat-provider";

const STARTERS = [
  "How much is a cleaning?",
  "I'd like to book a visit",
  "I need to move my appointment",
];

export default function ChatPanel({
  className = "",
  focusInput = false,
  close,
}: {
  className?: string;
  focusInput?: boolean;
  close?: ReactNode;
}) {
  const { messages, draft, setDraft, waiting, problem, send, startOver } = useChat();
  const call = useCall();
  const onCall = call.stage !== "idle";
  const list = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const id = useId();

  // Keep the newest message in view.
  useEffect(() => {
    list.current?.scrollTo({ top: list.current.scrollHeight });
  }, [messages, waiting, problem, onCall]);

  useEffect(() => {
    if (focusInput) input.current?.focus({ preventScroll: true });
  }, [focusInput]);

  function submit(event: FormEvent) {
    event.preventDefault();
    send(draft);
    input.current?.focus({ preventScroll: true });
  }

  return (
    <section
      aria-label="Chat with the front desk"
      className={`flex flex-col bg-white p-5 text-ink sm:p-7 ${className}`}
    >
      <header className="flex items-start justify-between gap-4 pb-4">
        <div>
          <h2 className="text-xl font-semibold">Front desk</h2>
          <p className="text-sm">
            You&apos;re {onCall ? "talking to" : "chatting with"} our AI receptionist.
          </p>
        </div>
        <div className="flex shrink-0 items-center gap-1">
          {!onCall && messages.length > 1 && (
            <button
              type="button"
              onClick={startOver}
              disabled={waiting}
              className="rounded-full px-3 py-1.5 text-sm font-medium underline underline-offset-4 disabled:opacity-40"
            >
              Start over
            </button>
          )}
          {!onCall && (
            <button
              type="button"
              onClick={call.start}
              className="rounded-full bg-berry px-4 py-1.5 text-sm font-semibold text-white"
            >
              Talk
            </button>
          )}
          {close}
        </div>
      </header>

      {onCall ? (
        <CallView />
      ) : (
        <>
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
            <label htmlFor={id} className="sr-only">
              Your message
            </label>
            <input
              id={id}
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
        </>
      )}
    </section>
  );
}
