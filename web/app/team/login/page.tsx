import type { Metadata } from "next";
import LoginForm from "@/components/team/login-form";

export const metadata: Metadata = { title: "Log in to BSD" };

export default function LoginPage() {
  return (
    <main className="grid min-h-dvh lg:grid-cols-[1.1fr_1fr]">
      <div className="flex flex-col justify-between gap-10 bg-gum p-7 sm:p-12">
        <p className="text-xl font-bold tracking-tight">BSD</p>
        <p className="max-w-[14ch] text-5xl font-bold leading-[0.96] tracking-tight sm:text-7xl">
          See what your front desk did today
        </p>
        <div aria-hidden="true" className="hidden gap-1.5 sm:flex">
          {[9, 12, 15, 15, 12, 9].map((height, index) => (
            <span
              key={index}
              className="flex-1 rounded-[50%_50%_44%_44%/1.6rem_1.6rem_2.4rem_2.4rem] bg-white"
              style={{ height: `${height}rem` }}
            />
          ))}
        </div>
      </div>
      <div className="flex items-center p-7 sm:p-12">
        <LoginForm />
      </div>
    </main>
  );
}
