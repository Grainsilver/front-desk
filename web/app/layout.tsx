import type { Metadata } from "next";
import "@fontsource-variable/bricolage-grotesque";
import "./globals.css";

export const metadata: Metadata = {
  title: "BSD",
  description: "Ask a question or book a visit with our front desk, day or night.",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en" className="antialiased" data-scroll-behavior="smooth">
      <body className="font-sans">{children}</body>
    </html>
  );
}
