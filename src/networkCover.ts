import { catalog } from "./catalog";

// A shelf and its details dialog can show the same book. Share work, cap
// simultaneous transfers and skip jobs whose cards have left the viewport.
type Listener = (image: string | null, failed?: boolean) => void;
interface Job {
  book: string | null;
  file: string;
  listeners: Set<Listener>;
}
function coverQueue(limit: number, rootMargin: string) {
  const jobs = new Map<string, Job>();
  const queue = new Set<Job>();
  let running = 0;

  function pump() {
    for (const job of queue) {
      if (running >= limit) break;
      queue.delete(job);
      running++;
      void load(job);
    }
  }

  async function load(job: Job) {
    let image: string | null = null;
    let failed = false;
    try {
      image = await catalog<string | null>(
        job.book === null
          ? { op: "image", id: job.file }
          : { op: "networkCover", book: job.book, file: job.file },
      );
    } catch {
      // Native errors are logged without paths. Offline cards keep their title.
      failed = true;
    } finally {
      running--;
      jobs.delete(job.file);
      pump();
    }
    for (const listener of job.listeners) listener(image, failed);
  }

  return function observe(element: Element, book: string | null, file: string, listener: Listener) {
    let disposed = false;
    function unsubscribe() {
      const job = jobs.get(file);
      if (!job) return;
      job.listeners.delete(show);
      if (!job.listeners.size && queue.delete(job)) jobs.delete(file);
    }
    function show(image: string | null, failed?: boolean) {
      disposed = true;
      observer.disconnect();
      listener(image, failed);
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (disposed) return;
        if (!entries.at(-1)?.isIntersecting) return unsubscribe();
        let job = jobs.get(file);
        if (!job) {
          job = { book, file, listeners: new Set() };
          jobs.set(file, job);
          queue.add(job);
        }
        job.listeners.add(show);
        pump();
      },
      { rootMargin },
    );
    observer.observe(element);
    return () => {
      disposed = true;
      observer.disconnect();
      unsubscribe();
    };
  };
}
// Local previews can start just before scrolling into view. A remote
// download still requires a visible card and never blocks local artwork.
const remote = coverQueue(2, "0px");
const local = coverQueue(4, "240px 0px");
export function observeCover(element: Element, book: string, file: string, listener: Listener) {
  return remote(element, book, file, (image) => listener(image));
}
export function observeLocalCover(element: Element, id: string, listener: Listener) {
  return local(element, null, id, listener);
}
