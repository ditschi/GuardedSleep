import { screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { createFakeController } from "../lib/contract/fake-controller";
import { open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

describe("the brand mark", () => {
  // spec: ui-appearance/mark-in-the-app
  it("stands at 28 px next to the name on Home, which is also the role choice", async () => {
    open("/", createFakeController());
    const mark = await screen.findByTestId("brand_mark");
    expect(mark).toHaveAttribute("src", "/logo.svg");
    expect(mark).toHaveAttribute("width", "28");
    expect(mark).toHaveAttribute("height", "28");
    expect(mark).toHaveAttribute("alt", "");
    expect(mark.parentElement).toHaveTextContent("GuardedSleep");
  });

  // spec: ui-appearance/mark-in-the-app
  it("is not on the monitor", async () => {
    open("/parent", parentController());
    await screen.findByTestId("parent_headline");
    expect(screen.queryByTestId("brand_mark")).toBeNull();
  });
});
