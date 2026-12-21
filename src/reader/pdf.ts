import * as pdf from "pdfjs-dist/legacy/build/pdf.mjs";
import worker from "pdfjs-dist/legacy/build/pdf.worker.min.mjs?url";
import { type Adapter, check, fixed, type Source } from "./types";

pdf.GlobalWorkerOptions.workerSrc = worker;

export async function documentAdapter(source: Source, signal: AbortSignal): Promise<Adapter> {
  const data = await source.whole(signal);
  const task = pdf.getDocument({
    data,
    verbosity: 0,
    useWasm: false,
    useWorkerFetch: false,
    enableXfa: false,
    disableAutoFetch: true,
    disableStream: true,
    disableRange: true,
    maxImageSize: 16000000,
    canvasMaxAreaInBytes: 24000000,
  });
  let deadline: number | undefined;
  const stop = () => {
    void task.destroy();
  };
  signal.addEventListener("abort", stop, { once: true });
  try {
    const doc = await Promise.race([
      task.promise,
      new Promise<never>((_, reject) => {
        deadline = window.setTimeout(() => reject(Error("limit")), 30000);
      }),
    ]);
    check(signal);
    if (doc.numPages > 15000) throw Error("limit");
    const sections = Array.from({ length: doc.numPages }, (_, i) => ({
      key: String(i + 1),
      title: "",
    }));
    try {
      const outline = (await doc.getOutline()) ?? [];
      let count = 0;
      while (outline.length && count++ < 500) {
        check(signal);
        const item = outline.shift();
        if (!item) break;
        const dest =
          typeof item.dest === "string" ? await doc.getDestination(item.dest) : item.dest;
        if (dest?.[0] != null) {
          const ref = dest[0];
          const target = sections[typeof ref === "number" ? ref : await doc.getPageIndex(ref)];
          if (target && !target.title) target.title = item.title.slice(0, 180);
        }
        if (item.items) outline.unshift(...item.items.slice(0, 500));
      }
    } catch {
      check(signal);
    }
    return {
      ...fixed,
      name: `PDF.js ${pdf.version}`,
      sections,
      search: true,
      async page(index, abort) {
        const page = await doc.getPage(index + 1);
        check(abort);
        const unit = page.getViewport({ scale: 1 });
        const scale = Math.min(
          3,
          2400 / Math.max(unit.width, unit.height),
          Math.sqrt(4_000_000 / (unit.width * unit.height)),
        );
        const viewport = page.getViewport({ scale });
        if (
          !Number.isFinite(viewport.width + viewport.height) ||
          viewport.width < 1 ||
          viewport.height < 1
        )
          throw Error("invalid");
        const canvas = document.createElement("canvas");
        canvas.width = Math.ceil(viewport.width);
        canvas.height = Math.ceil(viewport.height);
        const rendering = page.render({
          canvas,
          viewport,
          annotationMode: pdf.AnnotationMode.DISABLE,
        });
        const cancel = () => rendering.cancel();
        abort.addEventListener("abort", cancel, { once: true });
        try {
          await rendering.promise;
          check(abort);
          return canvas;
        } finally {
          abort.removeEventListener("abort", cancel);
          page.cleanup();
        }
      },
      async text(index, abort) {
        const page = await doc.getPage(index + 1);
        check(abort);
        const reader = page.streamTextContent().getReader();
        let text = "";
        try {
          for (;;) {
            const { done, value } = await reader.read();
            if (done) break;
            check(abort);
            for (const item of value.items) if ("str" in item) text += `${item.str} `;
            if (text.length > 500000) break;
          }
          return [{ text }];
        } finally {
          await reader.cancel();
          page.cleanup();
        }
      },
      close() {
        signal.removeEventListener("abort", stop);
        stop();
      },
    };
  } catch (e) {
    signal.removeEventListener("abort", stop);
    stop();
    if (e instanceof Error && e.name === "PasswordException") throw Error("protected");
    throw e;
  } finally {
    clearTimeout(deadline);
  }
}
