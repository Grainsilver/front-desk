import { Suspense } from "react";
import Chat from "@/components/chat";
import Services from "@/components/services";

export default function Home() {
  return (
    <div className="mx-auto flex min-h-dvh max-w-6xl flex-col px-5 py-6 sm:px-8">
      <header className="text-xl font-bold tracking-tight">Bright Smile Dental</header>

      <main className="grid flex-1 grid-cols-1 items-center gap-10 py-10 lg:grid-cols-[1fr_1.05fr] lg:gap-16">
        <div>
          <h1 className="max-w-[13ch] text-5xl font-bold leading-[0.98] tracking-tight text-balance sm:text-6xl lg:text-7xl">
            Your next visit is a message away
          </h1>
          <p className="mt-6 max-w-[42ch] text-lg">
            Ask about prices and opening hours, or book, move and cancel an appointment. The front
            desk answers day and night.
          </p>

          <h2 className="mt-10 text-lg font-semibold">Services</h2>
          <Suspense fallback={<p className="mt-2">Loading prices…</p>}>
            <Services />
          </Suspense>
        </div>

        <Chat />
      </main>

      <footer className="pb-2 text-sm">
        Bright Smile Dental is a made-up clinic, built as a portfolio demo. Please don&apos;t enter
        real names or phone numbers.
      </footer>
    </div>
  );
}