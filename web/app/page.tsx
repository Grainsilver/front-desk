import Link from "next/link";
import { Suspense } from "react";
import AskButton from "@/components/ask-button";
import ChatPanel from "@/components/chat-panel";
import Dentists from "@/components/site/dentists";
import Hours from "@/components/site/hours";
import SiteShell from "@/components/site/site-shell";
import Smile, { MoreServices, SmileRow } from "@/components/site/smile";

const REQUESTS = [
  "Are you open on Saturday?",
  "What's free next Tuesday morning?",
  "I need to move my appointment",
  "How long does whitening take?",
  "Can a person call me back?",
];

const QUESTIONS = [
  {
    question: "Am I talking to a real person?",
    answer:
      "No. The front desk chat is an AI receptionist. It can answer questions and look after your appointments. If you'd rather speak to someone, ask, and it will pass your number to our team.",
  },
  {
    question: "How do I know my visit is really booked?",
    answer:
      "It reads the details back and waits for you to say yes. It only tells you you're booked once the visit is saved in our calendar.",
  },
  {
    question: "Can I move or cancel?",
    answer: "Yes. Give the chat the phone number you booked with, and tell it what you'd like to change.",
  },
  {
    question: "What if it's an emergency?",
    answer:
      "Don't wait for a chat. If you have trouble breathing, bleeding that won't stop or a serious injury, call 911.",
  },
];

const wide = "mx-auto max-w-6xl px-5 sm:px-8";
const heading = "max-w-[18ch] text-4xl font-bold leading-none tracking-tight text-balance sm:text-6xl";

export default function Home() {
  return (
    <SiteShell>
      <div className="bg-gum">
        <header className={`${wide} flex items-center justify-between gap-6 py-6`}>
          <a href="#top" className="text-xl font-bold tracking-tight">
            BSD
          </a>
          <div className="flex items-center gap-7 font-medium">
            <nav aria-label="Main" className="hidden gap-7 md:flex">
              <a href="#services" className="underline-offset-4 hover:underline">Services</a>
              <a href="#hours" className="underline-offset-4 hover:underline">Hours</a>
              <a href="#dentists" className="underline-offset-4 hover:underline">Dentists</a>
              <a href="#questions" className="underline-offset-4 hover:underline">Questions</a>
            </nav>
            <Link
              href="/team/login" prefetch={false}
              className="rounded-full border-2 border-ink px-4 py-1.5 hover:bg-ink hover:text-white"
            >
              Staff login
            </Link>
          </div>
        </header>

        <div
          id="top"
          className={`${wide} grid grid-cols-1 items-center gap-10 pb-16 pt-6 lg:grid-cols-[1fr_1.05fr] lg:gap-16 lg:pb-20`}
        >
          <div>
            <h1 className="max-w-[13ch] text-5xl font-bold leading-[0.96] tracking-tight text-balance sm:text-7xl lg:text-[5.25rem]">
              Your next visit is a message away
            </h1>
            <p className="mt-7 max-w-[38ch] text-xl">
              Type or talk to ask a price, find a time, or change your appointment. The front desk
              answers day and night, even when the clinic is closed.
            </p>
          </div>
          <div id="front-desk">
            <ChatPanel className="h-[35rem] max-h-[85dvh] rounded-[2.5rem]" />
          </div>
        </div>
      </div>

      <main>
        <section id="services" aria-labelledby="services-title" className="bg-ink text-white">
          <Suspense fallback={<SmileRow />}>
            <Smile />
          </Suspense>
          <div className={`${wide} grid gap-6 pb-20 pt-4 md:grid-cols-[1.4fr_1fr] md:items-end`}>
            <h2 id="services-title" className={heading}>
              Know the price before you open wide
            </h2>
            <p className="max-w-[38ch] text-lg">
              These are the prices we charge today. Pick a tooth to ask the front desk about it.
            </p>
            <Suspense>
              <MoreServices />
            </Suspense>
          </div>
        </section>

        <section aria-labelledby="ask-title" className="bg-blush">
          <div className={`${wide} py-20 sm:py-28`}>
            <h2 id="ask-title" className="text-xl font-semibold">
              Things people ask the front desk
            </h2>
            <ul className="mt-6">
              {REQUESTS.map((request) => (
                <li key={request} className="border-t-2 border-ink last:border-b-2">
                  <AskButton
                    question={request}
                    className="w-full py-4 text-left text-3xl font-bold leading-tight tracking-tight hover:text-berry sm:py-5 sm:text-5xl"
                  >
                    {request}
                  </AskButton>
                </li>
              ))}
            </ul>
          </div>
        </section>

        <section id="hours" aria-labelledby="hours-title" className={`${wide} py-20 sm:py-28`}>
          <h2 id="hours-title" className={heading}>
            When we&apos;re in the building
          </h2>
          <Suspense fallback={<p className="mt-8 text-lg">Loading opening hours…</p>}>
            <Hours />
          </Suspense>
        </section>

        <section id="dentists" aria-labelledby="dentists-title" className="bg-gum">
          <div className={`${wide} py-20 sm:py-28`}>
            <h2 id="dentists-title" className={heading}>
              Three smiles you&apos;ll get to know
            </h2>
            <Dentists />
          </div>
        </section>

        <section
          id="questions"
          aria-labelledby="questions-title"
          className={`${wide} grid gap-10 py-20 sm:py-28 lg:grid-cols-[1fr_1.4fr]`}
        >
          <h2 id="questions-title" className={heading}>
            Before you book
          </h2>
          <div>
            {QUESTIONS.map(({ question, answer }) => (
              <details key={question} className="border-t-2 border-ink py-4 last:border-b-2">
                <summary className="cursor-pointer text-xl font-semibold sm:text-2xl">
                  {question}
                </summary>
                <p className="max-w-[60ch] pt-3 text-lg">{answer}</p>
              </details>
            ))}
          </div>
        </section>
      </main>

      <footer className="bg-ink text-white">
        <div className={`${wide} flex flex-col gap-3 pb-28 pt-12 sm:pb-12`}>
          <p className="text-2xl font-bold tracking-tight">BSD</p>
          <p className="max-w-[60ch]">
            This is a made-up clinic, built as a portfolio demo. The dentists aren&apos;t real
            people. Please don&apos;t enter real names or phone numbers.
          </p>
        </div>
      </footer>
    </SiteShell>
  );
}
