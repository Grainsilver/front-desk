import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // Hides the small developer badge. Real errors still show.
  devIndicators: false,
  cacheComponents: true,
  partialPrefetching: true,
  // Lets the team upload PDFs of up to 10 MB.
  experimental: { serverActions: { bodySizeLimit: "11mb" } },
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
