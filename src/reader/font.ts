import { ref } from "vue";

export const fontReady = ref(false);
let face: FontFace | undefined;
async function store(bytes?: ArrayBuffer | null) {
  const db = await new Promise<IDBDatabase>((resolve, reject) => {
    const req = indexedDB.open("strigis.font", 1);
    req.onupgradeneeded = () => req.result.createObjectStore("fonts");
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(Error("storage"));
  });
  try {
    return await new Promise<ArrayBuffer | undefined>((resolve, reject) => {
      const tx = db.transaction("fonts", bytes === undefined ? "readonly" : "readwrite");
      const data = tx.objectStore("fonts");
      const request =
        bytes === undefined ? data.get(1) : bytes === null ? data.delete(1) : data.put(bytes, 1);
      tx.oncomplete = () => resolve(bytes === undefined ? request.result : undefined);
      tx.onabort = () => reject(Error("storage"));
    });
  } finally {
    db.close();
  }
}
export const fontLimit = 5 * 1024 * 1024;
export function validateFont(data: ArrayBuffer) {
  if (data.byteLength < 28 || data.byteLength > fontLimit) throw Error("font");
  const view = new DataView(data);
  if (![0x00010000, 0x4f54544f].includes(view.getUint32(0))) throw Error("font");
  const count = view.getUint16(4);
  if (!count || count > 256 || 12 + 16 * count > data.byteLength) throw Error("font");
  for (let i = 12; i < 12 + 16 * count; i += 16) {
    if (view.getUint32(i + 8) + view.getUint32(i + 12) > data.byteLength) throw Error("font");
  }
}
export async function localFont(file?: File | null) {
  if (file === undefined && face) return;
  if (file && file.size > fontLimit) throw Error("font");
  const bytes = file ? await file.arrayBuffer() : file === null ? null : await store();
  if (bytes === undefined) return;
  let next: FontFace | undefined;
  if (bytes) {
    validateFont(bytes);
    next = await new FontFace("StrigisLocal", bytes).load();
  }
  if (file !== undefined) await store(bytes);
  if (face) document.fonts.delete(face);
  face = next;
  if (next) document.fonts.add(next);
  fontReady.value = !!next;
}
