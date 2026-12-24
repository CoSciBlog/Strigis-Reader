import assert from "node:assert/strict";
import { test } from "node:test";
import { runSuites, testPlan } from "./test-app.ts";

test("worker counts are bounded and small machines run one suite at a time", () => {
  assert.deepEqual(testPlan(1), { browsers: 1, native: 1, overlap: false });
  assert.deepEqual(testPlan(4), { browsers: 2, native: 2, overlap: false });
  assert.deepEqual(testPlan(6), { browsers: 3, native: 3, overlap: true });
  assert.deepEqual(testPlan(64), { browsers: 6, native: 4, overlap: true });
  assert.deepEqual(testPlan(16, true), testPlan(1));
});

for (const overlap of [true, false]) {
  test(`schedule both suites, overlap=${overlap}`, async (t) => {
    const timings = t.mock.method(console, "log", () => {});
    const calls: string[] = [];
    const suites = ["web", "native"].map((name) => ({
      name,
      async run() {
        calls.push(name);
        await Promise.resolve();
        calls.push(`${name} done`);
      },
    }));
    assert.equal(await runSuites(suites, overlap), true);
    assert.equal(timings.mock.callCount(), 2);
    assert.deepEqual(
      calls,
      overlap
        ? ["web", "native", "web done", "native done"]
        : ["web", "web done", "native", "native done"],
    );
  });
  test(`failures propagate without losing the second result, overlap=${overlap}`, async (t) => {
    t.mock.method(console, "log", () => {});
    const error = t.mock.method(console, "error", () => {});
    let finished = false;
    const passed = await runSuites(
      [
        { name: "broken", run: () => Promise.reject(new Error("failure")) },
        {
          name: "other",
          async run() {
            await Promise.resolve();
            finished = true;
          },
        },
      ],
      overlap,
    );
    assert.equal(passed, false);
    assert.equal(finished, true);
    assert.equal(error.mock.callCount(), 1);
  });
}
