"use client";

import { useRouter } from "next/navigation";
import { useEffect } from "react";

// Fetches the latest every 10 seconds, but only while someone is looking.
export default function Refresh() {
  const router = useRouter();

  useEffect(() => {
    const timer = setInterval(() => {
      if (document.visibilityState === "visible") router.refresh();
    }, 10_000);
    return () => clearInterval(timer);
  }, [router]);

  return null;
}
