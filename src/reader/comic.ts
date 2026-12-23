import { type Adapter, fixed, type Source } from "./types";
export function comic(source: Source): Adapter {
  const collator = new Intl.Collator("en", { numeric: true });
  const pages = source.info.images
    .map((key, index) => ({ key, index, title: key.split("/").pop() ?? "" }))
    .sort((a, b) => collator.compare(a.key, b.key));
  return {
    ...fixed,
    name: "CBZ",
    sections: pages,
    search: false,
    async page(index, signal) {
      const ref = pages[index];
      if (!ref) throw Error("invalid");
      const img = await source.bitmap(ref.index, signal);
      try {
        const canvas = document.createElement("canvas");
        canvas.dataset.image = String(ref.index);
        canvas.width = img.width;
        canvas.height = img.height;
        const ctx = canvas.getContext("2d");
        if (!ctx) throw Error("invalid");
        ctx.drawImage(img, 0, 0);
        return canvas;
      } finally {
        img.close();
      }
    },
    close() {},
  };
}
