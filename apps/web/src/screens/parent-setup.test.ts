import { render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it } from "vitest";
import App from "../App.svelte";
import { createFakeController } from "../lib/contract/fake-controller";

describe("parent setup screen", () => {
  afterEach(() => window.history.replaceState(null, "", "/"));

  it("names the single point of failure in one sentence", async () => {
    // spec: link-supervision/onboarding-names-the-single-point-of-failure
    window.history.replaceState(null, "", "/parent/pair");
    render(App, { controller: createFakeController() });
    expect(await screen.findByTestId("parent_single_point_of_failure")).toBeVisible();
  });
});
