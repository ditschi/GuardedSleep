import { screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import {
  babyController,
  open,
  parentController,
  resetScreenAfterEach,
} from "../test/screen-fixtures";
import { GLYPHS } from "../lib/ui/glyphs";

resetScreenAfterEach();

const PARENT_ROWS = ["alerts", "display", "language", "about", "advanced"];
const BABY_ROWS = ["detection", "talk", "language", "about", "advanced"];

/** The row starts with a symbol that screen readers skip, and its name is still its label. */
function expectSymbol(row: HTMLElement): void {
  const tile = row.querySelector(".gs-symbol-tile");
  expect(row.firstElementChild).toBe(tile);
  expect(tile?.querySelector("svg")).toHaveAttribute("aria-hidden", "true");
  expect(tile?.textContent?.trim()).toBe("");
}

describe("Settings rows carry a leading symbol", () => {
  for (const [name, controller, rows] of [
    ["parent", parentController, PARENT_ROWS],
    ["baby", babyController, BABY_ROWS],
  ] as const) {
    // spec: ui-appearance/parent-settings-list
    it(`on every ${name} row, in the same order`, async () => {
      open("/settings", controller());
      await screen.findByTestId("settings_row_advanced");
      const found = [...document.querySelectorAll<HTMLElement>("[data-testid^=settings_row_]")];
      expect(found.map((row) => row.dataset.testid)).toEqual(
        rows.map((id) => `settings_row_${id}`),
      );
      found.forEach(expectSymbol);
      // The language row shows a globe, not the "more" dots.
      expect(screen.getByTestId("settings_row_language").querySelector("path")).toHaveAttribute(
        "d",
        GLYPHS.globe,
      );
      expectSymbol(screen.getByTestId("settings_device_name_label"));
    });
  }
});
