import { type Adapter, type Block, check, flowing, type Section, type Source } from "./types";
export async function reflow(source: Source, signal: AbortSignal): Promise<Adapter> {
  const worker = new Worker(new URL("./parser.worker.ts", import.meta.url), { type: "module" });
  let sequence = 0,
    stopped = false;
  const pending = new Map<
    number,
    { finish: (value: unknown) => void; fail: (reason: Error) => void }
  >();
  function close() {
    stopped = true;
    worker.terminate();
    for (const task of pending.values()) task.fail(Error("invalid"));
    pending.clear();
  }
  signal.addEventListener("abort", close, { once: true });
  worker.onerror = close;
  worker.onmessage = ({ data }) => {
    const task = pending.get(data.id);
    if (!task) return;
    pending.delete(data.id);
    if (data.error) task.fail(Error(data.error));
    else task.finish(data.value);
  };
  async function request<T>(args: object, bytes?: Uint8Array<ArrayBuffer>) {
    if (stopped) throw Error("cancelled");
    const id = ++sequence;
    const timer = setTimeout(close, 12000);
    try {
      return await new Promise<T>((resolve, fail) => {
        pending.set(id, { finish: (value) => resolve(value as T), fail });
        worker.postMessage({ ...args, bytes, id }, bytes ? [bytes.buffer] : []);
      });
    } finally {
      clearTimeout(timer);
      pending.delete(id);
    }
  }
  const epub = source.info.format === "EPUB";
  if (epub && source.info.styles?.length) worker.postMessage({ styles: source.info.styles });
  const info = epub
    ? { sections: source.info.sections, name: "EPUB · parse5" }
    : await request<{ sections: Section[]; name: string }>(
        { open: true },
        await source.whole(signal),
      );
  check(signal);
  return {
    ...flowing,
    ...info,
    close,
    async text(index, abort) {
      const bytes = epub ? await source.part(index, abort) : undefined;
      check(abort);
      const result = await request<Block[]>(
        { index, key: info.sections[index]?.key, images: source.info.images },
        bytes,
      );
      check(abort);
      return result;
    },
  };
}
