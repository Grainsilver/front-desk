import "server-only";

// Where the Rust server is. Online, Vercel fills this in.
export const BACKEND_URL = (process.env.BACKEND_URL ?? "http://127.0.0.1:8080").replace(/\/$/, "");
