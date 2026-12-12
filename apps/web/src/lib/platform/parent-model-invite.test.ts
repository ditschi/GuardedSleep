import { describe, expect, it } from "vitest";
import { Effects, Sink, parentModelHarness } from "../../test/parent-model-harness";
import { createFakeController } from "../contract/fake-controller";

/** `parent-invite`: the web client never offers the action and never shows an invite. */
describe("invites on the web parent", () => {
  // spec: parent-invite/web-never-offers
  it("starts with no entry and no invite, even after a connection", () => {
    const h = parentModelHarness(new Sink(), new Effects(), 0.12);
    expect(h.state.inviteEntry).toBe("hidden");
    expect(h.state.invite).toBeNull();
  });

  // spec: parent-invite/web-never-offers
  it("a request from the contract does nothing and leaves no invite", () => {
    const c = createFakeController();
    c.requestInvite();
    c.confirmInvite(true);
    c.cancelInvite();
    let invite: unknown = "unset";
    c.parent.subscribe((s) => (invite = s.invite))();
    expect(invite).toBeNull();
  });
});
