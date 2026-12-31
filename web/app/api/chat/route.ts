import { BACKEND_URL } from "@/lib/backend";

// The browser talks to this route, and this route talks to the Rust server.
export async function POST(request: Request) {
  try {
    const response = await fetch(`${BACKEND_URL}/chat`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        // Lets the server limit how much one visitor can send.
        "x-visitor": request.headers.get("x-forwarded-for") ?? "",
      },
      body: await request.text(),
      signal: AbortSignal.timeout(60_000),
    });

    return Response.json(await response.json(), { status: response.status });
  } catch {
    return Response.json(
      { error: "Our front desk is offline. Please try again in a few minutes." },
      { status: 503 },
    );
  }
}
