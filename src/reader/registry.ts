import { comic } from "./comic";
import { plain } from "./plain";
import type { Adapter, Source } from "./types";
export async function adapter(source: Source, signal: AbortSignal): Promise<Adapter> {
  switch (source.info.format) {
    case "TXT":
    case "FB2":
      return plain(source);
    case "CBZ":
      return comic(source);
    case "PDF":
      return (await import("./pdf")).documentAdapter(source, signal);
    case "EPUB":
    case "AZW3":
    case "MOBI":
      return (await import("./reflow")).reflow(source, signal);
    default:
      throw Error("unsupported");
  }
}
