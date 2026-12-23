import type { Named } from "../catalog";
import { service } from "./service";
export interface Feed extends Named {
  indexed?: number;
  server: string;
  private: number;
}
export function listFeeds() {
  return service<Feed[]>("opds", "list");
}
