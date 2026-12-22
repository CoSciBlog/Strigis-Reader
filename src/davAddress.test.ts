import { expect, test } from "vitest";
import { davAddress } from "./davAddress";

test("complete DAV hosts while preserving the original port and path", () => {
  for (const host of [
    "cloud.example",
    "nas:8443/Books",
    "cloud.example/40Bücher",
    "127.0.0.1:8080/dav/",
    "[::1]:8443",
    "münchen.example/Books%20and%20more",
  ]) {
    expect(davAddress(`  ${host}  `)).toBe(`https://${host}`);
    expect(davAddress(`//${host}`)).toBe(`https://${host}`);
    expect(davAddress(davAddress(host))).toBe(`https://${host}`);
  }
});

test("leave schemes and invalid inputs for validation", () => {
  for (const value of [
    "",
    "/books",
    "http://nas",
    "HTTPS://nas/dav",
    "ftp://nas",
    "https:/nas",
    "user@cloud.example",
    "bad host",
    "cloud.example:bad",
  ]) {
    expect(davAddress(value)).toBe(value);
  }
});
