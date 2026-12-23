import { type Challenge, units } from "./insights";

const key = "strigis.challenges.v1";
export function loadChallenges(storage: Pick<Storage, "getItem">) {
  const raw = storage.getItem(key);
  if (raw) {
    const data = JSON.parse(raw);
    if (
      !Array.isArray(data.challenges) ||
      !data.challenges.every(
        (c: Challenge) =>
          c &&
          typeof c.name === "string" &&
          units.includes(c.unit) &&
          Number.isSafeInteger(c.target) &&
          c.target > 0 &&
          [c.from, c.to].every((d) => /^\d{4}-\d{2}-\d{2}$/u.test(d)),
      )
    )
      throw Error("challenges");
    return { challenges: data.challenges as Challenge[], badges: data.badges === true };
  }

  return { challenges: [], badges: false };
}
export function storeChallenges(
  storage: Pick<Storage, "setItem">,
  challenges: Challenge[],
  badges: boolean,
) {
  storage.setItem(key, JSON.stringify({ challenges, badges }));
}
