"use client";

export default function OfficeError() {
  return (
    <main className="max-w-xl p-5 sm:p-8">
      <h1 className="text-3xl font-bold leading-tight tracking-tight">
        The clinic&apos;s server isn&apos;t answering
      </h1>
      <p className="mt-3">Your bookings are safe. Check that the server is running and up to date, then try again.</p>
      <button
        onClick={() => window.location.reload()}
        className="mt-6 rounded-full bg-berry px-6 py-2.5 font-semibold text-white"
      >
        Try again
      </button>
    </main>
  );
}
