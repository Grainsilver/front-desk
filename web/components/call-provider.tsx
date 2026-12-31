"use client";

import { createContext, ReactNode, RefObject, useContext, useEffect, useRef, useState } from "react";
import { LineEvent, MicrophoneChoice, PhoneLine } from "@/lib/phone-line";

export type Caption = { from: "caller" | "receptionist"; text: string };
type Activity = "listening" | "hearing" | "thinking";
type Silence = { microphones: MicrophoneChoice[]; current: string } | null;
type Stage = "idle" | "connecting" | "live" | "ended";

type CallState = {
  stage: Stage;
  captions: Caption[];
  ending: string;
  muted: boolean;
  activity: Activity;
  silence: Silence;
  chooseMicrophone: (id: string) => void;
  line: RefObject<PhoneLine | null>;
  start: () => void;
  hangUp: () => void;
  toggleMute: () => void;
  leave: () => void;
};

const ENDINGS: Record<string, string> = {
  busy: "Every line is busy right now. Please try again in a minute, or type instead.",
  time: "We've reached the time limit for one call. You can start another, or type instead.",
  problem: "The call dropped. Please try again, or type instead.",
};

const CallContext = createContext<CallState | null>(null);

export function useCall() {
  const call = useContext(CallContext);
  if (!call) throw new Error("useCall must be used inside CallProvider");
  return call;
}

function explain(error: unknown) {
  const name = error instanceof DOMException ? error.name : "";
  if (name === "NotAllowedError") {
    return "Your browser blocked the microphone. Allow it for this site, then try again.";
  }
  if (name === "NotFoundError") return "We couldn't find a microphone on this device.";
  return "The call couldn't start on this browser. You can type instead.";
}

// One call at a time, shared by the chat in the page and the one that floats over it.
export function CallProvider({ children }: { children: ReactNode }) {
  const [stage, setStage] = useState<Stage>("idle");
  const [captions, setCaptions] = useState<Caption[]>([]);
  const [ending, setEnding] = useState("");
  const [muted, setMuted] = useState(false);
  const [activity, setActivity] = useState<Activity>("listening");
  const [silence, setSilence] = useState<Silence>(null);
  const line = useRef<PhoneLine | null>(null);

  // Leaving the page hangs up.
  useEffect(() => () => line.current?.close(), []);

  function hear(event: LineEvent) {
    if (event.type === "ready") setStage("live");
    if (event.type === "hearing" || event.type === "thinking") setActivity(event.type);
    if (event.type === "receptionist" || event.type === "turn") setActivity("listening");
    if (event.type === "silent") setSilence(event);
    if (event.type === "sound") setSilence(null);
    if (event.type === "ended") {
      setEnding(ENDINGS[event.reason] ?? "The call has ended.");
      setStage("ended");
    }
    if (event.type === "caller" || event.type === "receptionist") {
      const { type: from, text } = event;
      // Words arrive a few at a time, so they join the line that person is already on.
      setCaptions((current) => {
        const last = current.at(-1);
        return last?.from === from
          ? [...current.slice(0, -1), { from, text: last.text + text }]
          : [...current, { from, text }];
      });
    }
  }

  async function start() {
    line.current?.close();
    setCaptions([]);
    setEnding("");
    setMuted(false);
    setActivity("listening");
    setSilence(null);
    setStage("connecting");

    const next = new PhoneLine(hear);
    line.current = next;
    try {
      await next.open();
    } catch (error) {
      next.close();
      if (line.current !== next) return;
      setEnding(explain(error));
      setStage("ended");
    }
  }

  function hangUp() {
    line.current?.close();
    setEnding("The call has ended.");
    setStage("ended");
  }

  async function chooseMicrophone(id: string) {
    setSilence((current) => current && { ...current, current: id });
    try {
      await line.current?.useMicrophone(id);
    } catch (error) {
      line.current?.close();
      setEnding(explain(error));
      setStage("ended");
    }
  }

  function toggleMute() {
    if (!line.current) return;
    line.current.muted = !muted;
    setMuted(!muted);
  }

  return (
    <CallContext
      value={{
        stage, captions, ending, muted, activity, silence, chooseMicrophone, line, start, hangUp, toggleMute,
        leave: () => setStage("idle"),
      }}
    >
      {children}
    </CallContext>
  );
}
