import { expect, it } from "vitest";
import { formatDocumentTitle } from "./document-title";

it("formats the document title", () => {
  expect(formatDocumentTitle("Settings", "GuardedSleep")).toBe("Settings · GuardedSleep");
});
