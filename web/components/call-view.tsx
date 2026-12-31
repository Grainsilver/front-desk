"use client";

import { useEffect, useRef } from "react";
import { useCall } from "@/components/call-provider";

const UPPER = [0.62, 0.8, 1, 1, 0.8, 0.62];
const LOWER = [0.6, 0.8, 0.9, 0.9, 0.8, 0.6];

// A mouth that talks: the top teeth move with the receptionist, the bottom ones with you.
function Mouth() {
  const { line, stage } = useCall();
  const mouth = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (stage !== "live") return;
    let frame = 0;
    const shown = { top: 0, bottom: 0 };
    const draw = () => {
      shown.top += ((line.current?.receptionistLevel ?? 0) - shown.top) * 0.35;
      shown.bottom += ((line.current?.callerLevel ?? 0) - shown.bottom) * 0.35;
      mouth.current?.style.setProperty("--top", shown.top.toFixed(3));
      mouth.current?.style.setProperty("--bottom", shown.bottom.toFixed(3));
      frame = requestAnimationFrame(draw);
    };
    draw();
    return () => cancelAnimationFrame(frame);
  }, [stage, line]);

  return (
    <div ref={mouth} aria-hidden="true" className="mouth">
      <div className="mouth-top">
        {UPPER.map((height, index) => <span key={index} style={{ height: `${height * 4.5}rem` }} />)}
      </div>
      <div className="mouth-bottom">
        {LOWER.map((height, index) => <span key={index} style={{ height: `${height * 3}rem` }} />)}
      </div>
    </div>
  );
}

export default function CallView() {
  const {
    stage, captions, ending, muted, activity, silence, chooseMicrophone, start, hangUp, toggleMute, leave,
  } = useCall();
  const list = useRef<HTMLDivElement>(null);

  useEffect(() => {
    list.current?.scrollTo({ top: list.current.scrollHeight });
  }, [captions]);

  const live = muted
    ? "You're muted"
    : silence
      ? "We can't hear your microphone."
      : { listening: "Just talk. We're listening.", hearing: "We can hear you…", thinking: "One moment…" }[activity];
  const status = stage === "connecting" ? "Connecting…" : stage === "ended" ? ending : live;

  return (
    <>
      <Mouth />
      <p role="status" className={`pt-4 text-lg font-semibold ${stage === "ended" ? "" : "text-center"}`}>
        {status}
      </p>

      {stage === "live" && silence && !muted && (
        <label className="mt-3 block text-sm font-semibold">
          Try another microphone, or check that yours isn&apos;t switched off
          <select
            value={silence.current}
            onChange={(event) => chooseMicrophone(event.target.value)}
            className="mt-1.5 block w-full rounded-xl bg-blush px-3 py-2.5 text-base font-normal"
          >
            {silence.microphones.map(({ id, name }) => (
              <option key={id} value={id}>{name}</option>
            ))}
          </select>
        </label>
      )}

      <div ref={list} className="mt-2 flex-1 space-y-2 overflow-y-auto pb-3">
        {captions.map((caption, index) => (
          <p key={index} className="[overflow-wrap:anywhere]">
            <strong className="font-semibold">{caption.from === "caller" ? "You: " : "Front desk: "}</strong>
            {caption.text}
          </p>
        ))}
      </div>

      <div className="flex flex-wrap justify-center gap-2 pt-2">
        {stage === "ended" ? (
          <>
            <button type="button" onClick={start} className="rounded-full bg-berry px-6 py-3 font-semibold text-white">
              Call again
            </button>
            <button type="button" onClick={leave} className="rounded-full border-2 border-ink px-6 py-2.5 font-semibold hover:bg-ink hover:text-white">
              Type instead
            </button>
          </>
        ) : (
          <>
            <button
              type="button" onClick={toggleMute} disabled={stage !== "live"} aria-pressed={muted}
              className="rounded-full border-2 border-ink px-6 py-2.5 font-semibold disabled:opacity-50 aria-pressed:bg-ink aria-pressed:text-white"
            >
              {muted ? "Unmute" : "Mute"}
            </button>
            <button type="button" onClick={hangUp} className="rounded-full bg-berry px-6 py-3 font-semibold text-white">
              End call
            </button>
          </>
        )}
      </div>
    </>
  );
}
