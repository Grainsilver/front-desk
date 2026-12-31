"use client";

import { useEffect, useState } from "react";
import ChatPanel from "@/components/chat-panel";
import { useChat } from "@/components/chat-provider";

// The front desk follows the visitor once the main chat has scrolled away.
export default function FloatingChat() {
  const { open, setOpen } = useChat();
  const [mainChatVisible, setMainChatVisible] = useState(true);

  useEffect(() => {
    const mainChat = document.getElementById("front-desk");
    if (!mainChat) return;

    const observer = new IntersectionObserver(([entry]) =>
      setMainChatVisible(entry.isIntersecting),
    );
    observer.observe(mainChat);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    if (!open) return;
    const closeOnEscape = (event: KeyboardEvent) => event.key === "Escape" && setOpen(false);
    window.addEventListener("keydown", closeOnEscape);
    return () => window.removeEventListener("keydown", closeOnEscape);
  }, [open, setOpen]);

  if (open) {
    return (
      <div className="chat-rise fixed inset-x-2 bottom-2 z-50 sm:left-auto sm:right-6 sm:bottom-6 sm:w-[27rem]">
        <ChatPanel
          focusInput
          className="h-[36rem] max-h-[88dvh] rounded-[2rem] shadow-[0_24px_70px_-12px_rgb(27_42_73/0.55)]"
          close={
            <button
              type="button"
              onClick={() => setOpen(false)}
              className="rounded-full bg-ink px-4 py-1.5 text-sm font-semibold text-white"
            >
              Close
            </button>
          }
        />
      </div>
    );
  }

  if (mainChatVisible) return null;

  return (
    <button
      type="button"
      onClick={() => setOpen(true)}
      className="fixed bottom-5 right-5 z-50 rounded-full bg-berry px-7 py-4 text-lg font-semibold text-white shadow-[0_12px_36px_-8px_rgb(27_42_73/0.6)] hover:bg-ink"
    >
      Message the front desk
    </button>
  );
}
