import type { Saved } from "@/app/team/actions";

export default function SavedNote({ state }: { state: Saved }) {
  if (state.problem) return <p role="alert" className="font-medium text-berry">{state.problem}</p>;
  if (state.done) return <p role="status" className="font-medium">{state.done}</p>;
  return null;
}
