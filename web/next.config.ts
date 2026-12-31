import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // Hides the small developer badge. Real errors still show.
  devIndicators: false,
  // Short addresses that are easy to remember.
  redirects: async () => [
    { source: "/login", destination: "/team/login", permanent: false },
    { source: "/admin", destination: "/team/overview", permanent: false },
    { source: "/team/call-backs", destination: "/team/requests", permanent: false },
  ],
  cacheComponents: true,
  partialPrefetching: true,
  // Lets the team upload PDFs of up to 4 MB, which is the most Vercel allows.
  experimental: { serverActions: { bodySizeLimit: "4.4mb" } },
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
};

export default nextConfig;
