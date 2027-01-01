import { ReactNode } from "react";
import { CallProvider } from "@/components/call-provider";
import { ChatProvider } from "@/components/chat-provider";
import FloatingChat from "@/components/floating-chat";

// Every customer page sits inside this, so the front desk is always within reach.
export default function SiteShell({ children }: { children: ReactNode }) {
  return (
    <ChatProvider>
      <CallProvider>
        {children}
        <FloatingChat />
      </CallProvider>
    </ChatProvider>
  );
}
