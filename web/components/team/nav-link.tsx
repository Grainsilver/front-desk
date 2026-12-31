"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";

export default function NavLink({ href, label }: { href: string; label: string }) {
  const path = usePathname();
  const isCurrent = href === "/team" ? path === href : path.startsWith(href);

  return (
    <Link
      href={href}
      aria-current={isCurrent ? "page" : undefined}
      className="whitespace-nowrap rounded-xl px-3 py-2 text-white/80 hover:text-white aria-[current=page]:bg-gum aria-[current=page]:font-semibold aria-[current=page]:text-ink"
    >
      {label}
    </Link>
  );
}
