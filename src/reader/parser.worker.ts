import { kindle } from "./kindle";
import { blocks } from "./markup";

let palm: Awaited<ReturnType<typeof kindle>> | undefined;
let styles = new Map<string, string>();
self.onmessage = async ({ data }) => {
  if (data.styles) {
    styles = new Map(data.styles);
    return;
  }
  const { id, bytes, index, images, key } = data;
  try {
    if (data.open) {
      palm = await kindle(bytes);
      self.postMessage({ id, value: { sections: palm.sections, name: palm.name } });
    } else {
      const result = palm
        ? palm.read(index)
        : blocks(new TextDecoder("utf-8", { fatal: true }).decode(bytes), key, images, styles);
      self.postMessage({ id, value: result });
    }
  } catch (e) {
    self.postMessage({ id, error: e instanceof Error ? e.message : "invalid" });
  }
};
