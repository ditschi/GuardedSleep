import { render, screen, waitFor } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import App from "../App.svelte";
import { defaultLinkUi, type LinkUi, type ParentChipUi } from "../lib/contract";
import { createFakeController, type FakeController } from "../lib/contract/fake-controller";
import { locale } from "../lib/i18n/store";

function open(controller: FakeController) {
  window.history.replaceState(null, "", "/baby");
  return render(App, { controller });
}

const link = (over: Partial<LinkUi>): LinkUi => ({ ...defaultLinkUi(), ...over });

const CHIPS = [
  ["monitoring", "baby_chip_monitoring", "Parent is monitoring"],
  ["waiting", "baby_chip_waiting", "Waiting for a parent device"],
  ["not_monitoring", "baby_chip_not_monitoring", "Parent isn't monitoring"],
] as const satisfies readonly (readonly [ParentChipUi, string, string])[];

/** The baby kiosk's parent chip and bar (`connection-status` "Baby parent-monitoring state table"). */
describe("web baby: parent chip and bar", () => {
  let c: FakeController;
  beforeEach(() => {
    c = createFakeController();
    c.app.update((s) => ({ ...s, role: "baby", paired: true, monitoring: true }));
    c.baby.update((b) => ({ ...b, link: link({ phase: "connected" }) }));
  });
  afterEach(() => {
    window.history.replaceState(null, "", "/");
    locale.set("en");
  });

  // spec: web-client/web-baby-chip
  it.each(CHIPS)(
    "chip %s shows its own id and words, and no other chip",
    async (chip, id, words) => {
      c.baby.update((b) => ({ ...b, parentChip: chip }));
      open(c);
      expect(await screen.findByTestId(id)).toHaveTextContent(words);
      for (const [, other] of CHIPS) {
        if (other !== id) expect(screen.queryByTestId(other)).toBeNull();
      }
    },
  );

  it("sits directly above the status line", async () => {
    c.baby.update((b) => ({ ...b, parentChip: "monitoring" }));
    open(c);
    const chip = await screen.findByTestId("baby_chip_monitoring");
    const status = screen.getByTestId("baby_kiosk_status");
    expect(chip.compareDocumentPosition(status) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("shows the verified-parent bar and the deliberate stop as different shapes", async () => {
    c.baby.update((b) => ({ ...b, parentChip: "monitoring" }));
    open(c);
    await screen.findByTestId("baby_chip_monitoring");
    expect(screen.getByTestId("baby_kiosk_edge")).toHaveAttribute("data-shape", "bar");
    c.baby.update((b) => ({
      ...b,
      parentChip: "not_monitoring",
      link: link({ phase: "peer_stopped" }),
    }));
    await waitFor(() =>
      expect(screen.getByTestId("baby_kiosk_edge")).toHaveAttribute("data-shape", "split"),
    );
    expect(screen.getByTestId("baby_kiosk_mark_split")).toBeInTheDocument();
  });

  it("hides the chip during a talk", async () => {
    c.baby.update((b) => ({ ...b, parentChip: "monitoring" }));
    open(c);
    await screen.findByTestId("baby_chip_monitoring");
    c.baby.update((b) => ({ ...b, parentTalking: true }));
    await waitFor(() => expect(screen.queryByTestId("baby_chip_monitoring")).toBeNull());
    expect(screen.getByTestId("baby_talking")).toBeInTheDocument();
  });
});
