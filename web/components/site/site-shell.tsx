import { ReactNode } from "react";
import { CallProvider } from "@/components/call-provider";
import { ChatProvider } from "@/components/chat-provider";
import FloatingChat from "@/components/floating-chat";

// Online, anyone can find this page, so it has to be clear that the clinic isn't real.
function DemoNotice() {
  if (process.env.NODE_ENV !== "production") return null;
  return (
    <p className="bg-ink px-5 py-2 text-center text-sm text-white">
      This is a portfolio demo of a made-up clinic. Please don&apos;t enter real details.
    </p>
  );
}

// Every customer page sits inside this, so the front desk is always within reach.
export default function SiteShell({ children }: { children: ReactNode }) {
  return (
    <ChatProvider>
      <CallProvider>
        <DemoNotice />
        {children}
        <FloatingChat />
      </CallProvider>
    </ChatProvider>
  );
}
