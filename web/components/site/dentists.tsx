const DENTISTS = [
  {
    name: "Dr. Priya Shah",
    about: "Started the clinic. Explains every step before she does it, and will stop whenever you ask.",
    smile: "M20 40 Q100 130 180 40 Q100 62 20 40Z",
    teeth: "M38 49 Q100 68 162 49 L156 62 Q100 84 44 62Z",
  },
  {
    name: "Dr. Tomás Reyes",
    about: "Looks after children and anyone who hasn't seen a dentist for years. No lectures.",
    smile: "M15 58 Q100 96 185 34 Q150 118 86 112 Q38 106 15 58Z",
    teeth: "M34 68 Q104 94 170 50 L160 68 Q100 104 48 84Z",
  },
  {
    name: "Dr. Hana Lind",
    about: "Does our whitening. She'll tell you honestly if you don't need it.",
    smile: "M30 62 Q64 40 100 54 Q136 40 170 62 Q100 116 30 62Z",
    teeth: "M46 63 Q100 58 154 63 Q100 82 46 63Z",
  },
];

export default function Dentists() {
  return (
    <ul className="mt-12 grid gap-12 md:grid-cols-3 md:gap-10">
      {DENTISTS.map((dentist) => (
        <li key={dentist.name}>
          <svg viewBox="0 0 200 140" aria-hidden="true" className="w-full max-w-64">
            <path d={dentist.smile} className="fill-berry" />
            <path d={dentist.teeth} className="fill-white" />
          </svg>
          <h3 className="mt-5 text-2xl font-bold tracking-tight">{dentist.name}</h3>
          <p className="mt-2 max-w-[34ch] text-lg">{dentist.about}</p>
        </li>
      ))}
    </ul>
  );
}
