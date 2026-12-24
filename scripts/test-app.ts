import { spawn } from "node:child_process";
import { createRequire } from "node:module";
import { availableParallelism } from "node:os";

// Leave headroom for Edge renderers, Vite and the operating system.
export function testPlan(cpus: number, serial = false) {
  const capacity = serial ? 1 : cpus;
  return {
    browsers: Math.min(6, Math.max(1, Math.floor(capacity / 2))),
    native: Math.min(4, Math.max(1, Math.floor(capacity / 2))),
    overlap: capacity >= 6,
  };
}

type Suite = { name: string; run: () => Promise<void> };

export async function runSuites(suites: Suite[], overlap: boolean) {
  async function measure(suite: Suite) {
    const start = performance.now();
    try {
      await suite.run();
      return true;
    } catch (error) {
      console.error(suite.name, error);
      return false;
    } finally {
      console.log(`${suite.name} elapsed: ${((performance.now() - start) / 1000).toFixed(1)}s`);
    }
  }
  // Always collect both results, including when a tool cannot start.
  if (overlap) return (await Promise.all(suites.map(measure))).every(Boolean);
  let success = true;
  for (const suite of suites) if (!(await measure(suite))) success = false;
  return success;
}

function command(name: string, executable: string, args: string[]): Suite {
  return {
    name,
    run: () =>
      new Promise<void>((resolve, reject) => {
        const child = spawn(executable, args, { stdio: "inherit", windowsHide: true });
        child.once("error", reject);
        child.once("close", (code, signal) => {
          if (code === 0) resolve();
          else reject(new Error(`${name} exited with ${signal ?? code}`));
        });
      }),
  };
}

if (import.meta.main) {
  const args = process.argv.slice(2);
  if (args.some((arg) => arg !== "--serial")) throw Error("Usage: pnpm test:app [--serial]");
  const plan = testPlan(availableParallelism(), args.includes("--serial"));
  const cli = createRequire(import.meta.url).resolve("@playwright/test/cli");
  const suites = [
    command("Playwright", process.execPath, [cli, "test", `--workers=${plan.browsers}`]),
    command("Rust", "cargo", [
      "test",
      "--locked",
      "--manifest-path",
      "src-tauri/Cargo.toml",
      "--",
      "--include-ignored",
      `--test-threads=${plan.native}`,
    ]),
  ];
  console.log("App test plan", plan);
  console.time("App tests");
  if (!(await runSuites(suites, plan.overlap))) process.exitCode = 1;
  console.timeEnd("App tests");
}
